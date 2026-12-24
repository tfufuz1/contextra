# AGENTS.md — Einstiegsleitfaden für Gemini & Coding-Agenten

Contextra ist eine lokale, eingebettete Wissens- und Retrieval-Engine für DSGVO-RAG in Rust (Bibliothek `contextra`, Binary `contextra` mit CLI und Stdio-MCP-Server). Oberste Priorität ist die vollständige, nachweisbare Löschung ohne Reste (`D-224`, `docs/SPEC.md` §9.2.1). Physical AI ist zurückgestellt, ohne Zusage. **Projektsprache in Code-Kommentaren, Doku und Commits ist Deutsch.**

---

## 1. Sofort-Einstieg (erste 3 Schritte)

1. **Offene Aufgaben ermitteln:** `python3 tools/backlog.py <crate>` (ohne Argument: gesamter Workspace). Nur Einträge ohne offene `Wartet auf`-Abhängigkeiten beginnen, höchste Priorität zuerst (`P0 → P1 → P2 → P3 → P4`).
2. **Crate-Kontext laden:** `BACKLOG.md` des betroffenen Crates lesen (Aufgabe, Prüfbefehl, Wissen für Änderungen) sowie bei Architektur-/Formatfragen [`docs/SPEC-IMPL-8R.md`](docs/SPEC-IMPL-8R.md) und [`docs/SPEC.md`](docs/SPEC.md).
3. **Code statt Doku prüfen:** Jeden Befund vor dem Editieren direkt am aktuellen Code verifizieren (Doku nie ungeprüft übernehmen).

---

## 2. Verbindliche Architektur (Stand `D-211`, SPEC v10.2)

- **Finaler 1.0-Speicherkern-Entscheid:** **`O7 — Single-Truth-8R`** ([`D-211`](docs/entscheidungen/D-211-single-truth-8r-architekturentscheid.md), [`docs/SPEC-IMPL-8R.md`](docs/SPEC-IMPL-8R.md)).
  - **Alleinige Wahrheit:** `MFW5`-WAL + `SSTable V5` + atomares `MANIFEST` v3 (`STORE_FORMAT = 8`, `BLAKE3`-Digests + Compile-Time-`DurableFileWitness`).
  - **Entfernt in Phase 3 (`WS-4`/`WS-5`):** `CSG2`-Segmente (`csg2.rs`, `segment_merge.rs`, `purge_segments.rs`, `segments.rs`), `ACT7` (`catalog_state.rs`), `use_mmap`/`memmap2`, Legacy-`StorageEngine`/`txn/buffer.rs` sowie alle `tokio`/`tokio-util`/`futures`/`ahash`/`rand`-Abhängigkeiten aus Ring 0 und Ring 1 (`contextra-store/src <= 30.000 Prod-LoC`).
  - **Indizes (`Z-9`):** Ersetzbare `IndexCache`-Dateien (`Kind 4`, `idx-{id:016x}.cseg`), strikt getrennt in `MandatorySync` (`VisTable`, `MetadataIndex`, `RelationIndex` — bei Miss synchron vor erstem Treffer neu aufgebaut) und `RankingAsync` (`Text`, `Vector` — asynchron auf `ComputePool` L2).
  - **Löschen (`D-203`):** `delete` = logisches `Retired`; physische Bereinigung über `erase(..., Purged)`. **Ist:** LSM-Umschreiben, `CSG2`-Segmentbereinigung, `pending-delete.list`, Löschjournal und Löschbeleg; `verify-erased <Quelle>` belegt aus dem Löschbeleg. **Soll 1.0** (noch nicht gebaut): sie kombiniert `O(1)` `Subject-DEK`-`CryptoShred` (`keys/subjects.kdb`, 2-Slot Ping-Pong, `Hold-DEK` für `LegalHold`) + **Lethe/FADE-Tombstone-Compaction** auf `SSTable V5` + `IndexCache`-Abwurf + zweistufiges `verify-erased` + Ed25519-`DeletionProofV4`. Garantiegrenze nach `SPEC §9.2` (`D-101`) einhalten!
  - **Lesepfad (`D-196`):** `O_DIRECT` + 128-B-`CachePadded` S3-FIFO mit Laufzeit-`KernelCapabilities::probe` (Fallbacks für JetPack 6.x Linux 5.15 & JetPack 7.x Linux 6.8; formatneutraler `BufferedNoCache`-Fallback nach `EXP-3`), **niemals `mmap`**.
  - **Bedingte Eskalation (`D-207 §1.5`, `D-211`):** Bei reinem `AB-5`-Verstoß (`Block-WA ≥ 6,0×` mit bestandenem `AB-6`) greift `Blob-V6` (`docs/SPEC-IMPL-8R.md §11.2`). **Format 9S (`O2`, [`docs/Contextra-Store_Format_9S.md`](docs/Contextra-Store_Format_9S.md))** ist ausschließlich bedingter Fallback — **vor Eintritt einer Umkehrbedingung entsteht kein Format-9S-Code.**
- **Umsetzungsreihenfolge (VoI-gegateter Stufenpfad):** Phase 0 (CI/Messhygiene/`EXP-1`) → Phase 1 (Spur A: `StoreRescoreReader` direkt auf `SSTable V5`, `FlatIndex::new_sq8_only`, `SegmentedHnswCell` auf `ComputePool` L2, `IndexCache`/`Z-9`, AVX-512/NEON-Parität) → Phase 2 (EU-Compliance & `mlock`-Vault) → Phase 3 (`Single-Truth-8R` & `0 tokio`) → Phase 4 (Verifikation & revidierte Abnahme `B-539`).
- **Ringe (`capabilities.toml`, geprüft durch `tests/arch`):** Abhängigkeiten zeigen nur nach unten; Ring 0 und im Zielbild Ring 1 sind frei von `tokio`; `unsafe` nur in `contextra-sys` und `contextra-simd` (ab 1.1 `contextra-ffi`).

---

## 3. Normative Rangfolge (3-Schichten-Doku, `D-179`)

Bei Widerspruch gewinnt die niedrigere Zahl:

1. [`docs/SPEC.md`](docs/SPEC.md) (v10.2) — einziger stabiler Architektur-, Produkt- und Engineering-Vertrag.
2. [`docs/ENTSCHEIDUNGEN.md`](docs/ENTSCHEIDUNGEN.md) (Rev. 25, `D-180` bis `D-211`) + [`docs/SPEC-IMPL-8R.md`](docs/SPEC-IMPL-8R.md).
3. [`capabilities.toml`](capabilities.toml) — Ringe, Unsafe-Inseln, `may_depend_on`.
4. [`BACKLOG.md`](BACKLOG.md) (Regeln & crate-übergreifende Verträge) und `BACKLOG.md` je Crate (`D-194`). **Keine `PLAN.md`-, `HANDOFF.md`- oder Schatten-Auditdateien anlegen.**
5. Code am HEAD mit grünen Tests + automatisch generierte [`docs/WORKSPACE_MAP.md`](docs/WORKSPACE_MAP.md).
6. Beschreibend: `CLAUDE.md`, `README.md`, `GLOSSAR.md`, `tools/README.md`.
7. Informativ: `docs/research/`, `evidence/`.

---

## 4. Harte Code- & Engineering-Regeln (`SPEC §4`)

- **Zero-Panic (`R-1`):** Kein `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `unreachable!` und kein `[]`-Slicing im Produktionscode (`-F` verbietet auch `#[allow]`). Keine stillen Fehlerverluste (`let _ =`, `.ok()`, nur `warn!`).
- **Unsafe-Inseln (`R-2`):** `#![forbid(unsafe_code)]` außerhalb `contextra-sys` und `contextra-simd`; jeder `unsafe`-Block trägt `// SAFETY:`. Schlüsseltypen: kein `Clone`/`Default`/`Serialize`, geschwärztes `Debug`, `ZeroizeOnDrop`.
- **Determinismus (`R-3`):** Zeit nur über `Clock`/`BootClock`, Zufall über `Rng`, keine `std::collections::HashMap`/`HashSet` in Entscheidungslogik (`DetMap`/`DetSet` oder `BTreeMap`).
- **Locks (`R-5`):** Kein `.await` unter synchronem Lock; Lock-Rangordnung nach `SPEC §4 R-5` (ab Phase 3 Compile-Time `RankedMutex<T, RANK>`).
- **Fehlertyp (`R-6`):** Neue `ContextraError`-Varianten nur am Ende anhängen (`size_of::<ContextraError>() <= 24`).
- **Toolchain & Features (`R-7`, `R-11`):** Rust **`1.89.0`** (`rust-toolchain.toml`), immer `--locked`. Test-Features (`test-hooks`, `fault-injection`, `memory-only-storage`, `test-utils`) dürfen nie ins Release gelangen.
- **Rot-Probe (`R-12`):** Jedes neue Gate einmal absichtlich rot prüfen.

---

## 5. Pflicht-Befehle & Ressourcen-Disziplin (10-GB-RAM-Host)

**Speicherregel:** Cargo immer gezielt je Crate über `tools/cc/iso.sh <kommando>` starten (begrenzt RAM, lässt je nach freiem Speicher bis zu drei Läufe zu, Messungen mit `ISO_ALLEIN=1`, nutzt Platte statt tmpfs `/tmp`). Workspace-weite Läufe nur als Abschluss-Gate.

```sh
# Orientierung & Kontext ohne Vollcode-Suche
python3 tools/backlog.py <crate>
python3 tools/ctx.py checks                                        # 6/6 schnelle Gates ohne Cargo
python3 tools/ctx.py kontext -c store --ebene api --stdout         # öffentliche API eines Crates

# Formatierung, Lint & Zero-Panic-Gate (für geändertes Crate -p <crate>)
tools/cc/iso.sh cargo fmt --all -- --check
tools/cc/iso.sh cargo clippy -p <crate> --all-targets --locked -- -D warnings
tools/cc/iso.sh cargo clippy -p <crate> --lib --bins --locked -- \
  -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic \
  -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable

# Tests & Architektur-Gates
tools/cc/iso.sh cargo test -p <crate> --locked
tools/cc/iso.sh cargo test -p contextra-arch-tests --locked
tools/cc/iso.sh cargo deny check

# Nach Änderungen an Cargo.toml oder capabilities.toml immer ausführen:
python3 tools/extract/generate_workspace_map.py
```

---

## 6. Git-Workflow & Berichtsdisziplin

- **Ein Worktree je Auftrag (`D-228`):** `tools/cc/worktree.sh neu <kennung>`; integriert wird nur durch den Orchestrator als Fast-Forward nach `main`. Gezielt mit `git commit -m "..." -- <eigene Pfade>` committen (nie `git add -A` oder `-u`, kein Stash/Rebase/Push bei fremden Änderungen im Arbeitsbaum).
- **Ein Agent je Crate:** Regeln für paralleles Arbeiten in [`BACKLOG.md`](BACKLOG.md). Öffentliche Schnittstellen immer im `D-194`-Dreischritt ändern (ergänzen → Aufrufer umstellen → Altes entfernen), sodass `main` nach jedem Commit kompiliert.
- **Backlog als Protokoll (`D-194`):** Das `BACKLOG.md` je Crate und in der Wurzel dient aktiv als Übergabe-Protokoll. Während größerer Aufgaben das Crate-`BACKLOG.md` zwischendrin aktuell halten; nach jeder abgeschlossenen Aufgabe die `BACKLOG.md` aller betroffenen Crates **und** das Wurzel-[`BACKLOG.md`](BACKLOG.md) überarbeiten und alles Wichtige für nachfolgende Implementierer protokollieren (Ergebnis, Commit-Hash, verifizierte Tests/Messwerte, offene Reste, Schnittstellenänderungen). Keine separaten `HANDOFF.md`- oder `PLAN.md`-Dateien anlegen.
- **Ehrliche Evidenz im Bericht:** Strikt trennen zwischen **Verifiziert**, **Statisch geprüft**, **Soll / Ziel** und **Ungeprüft**. Benchmark-Baselines ändern sich nur mit neuer valider Messung (`MemorySwapMax=0`, `n ≥ 5`, `< 85 °C`), niemals um ein rotes Gate grün zu machen.
- **Anti-Patterns:** Erfolg vor `fdatasync`/`sync_dir` melden, blockierende I/O auf Tokio-Workern, unbegrenzte Queues, Stubs die Erfolg vortäuschen, Tests abschwächen oder ignorieren.
