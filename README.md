<img width="3168" height="1344" alt="CONTEXTRA Banner" src="https://github.com/user-attachments/assets/443fa9d1-7b8f-4ffe-aa61-46e85f5a414a" />

<p align="center"><b>CONTEXTRA</b></p>
<p align="center"><i>Lokale, eingebettete DSGVO-RAG-Engine in Rust mit dem Ziel einer sicheren, stabilen und vollständigen Löschung: deutsche Volltextsuche, SQ8/HNSW/ACORN-Vektoren, gegen Prozessabsturz und Fehlerinjektion geprüfte Datenhaltung.</i></p>

---

> **Projektstand (Stand 2026-12-21):** CONTEXTRA befindet sich in aktiver Entwicklung vor Version 1.0. Der Store-Kern (Format 8) ist gegen Prozessabsturz und Fehlerinjektion geprüft; Stromausfall-Festigkeit auf Blockgeräten und Dauerhaftigkeit bei 100.000 Dokumenten sind noch nicht nachgewiesen (Abnahme `B-539`). <!-- claim:C-01 --> Verbindliche 1.0-Speicherkern-Entscheidung ist **`O7 — Single-Truth-8R`** ([`D-211`](docs/entscheidungen/D-211-single-truth-8r-architekturentscheid.md), [`docs/SPEC-IMPL-8R.md`](docs/SPEC-IMPL-8R.md)). Die verbindliche Master-Spezifikation steht in [`docs/SPEC.md`](docs/SPEC.md), das Entscheidungsregister in [`docs/ENTSCHEIDUNGEN.md`](docs/ENTSCHEIDUNGEN.md), externe Aussagen und Kennzahlen in [`docs/CLAIMS.md`](docs/CLAIMS.md), die priorisierte Arbeitsliste in [`BACKLOG.md`](BACKLOG.md) und die automatisch generierte Crate-Karte in [`docs/WORKSPACE_MAP.md`](docs/WORKSPACE_MAP.md). Nachfolgend wird strikt zwischen **Ist-Stand im Code** und **Soll / Ziel (1.0 / 1.2)** getrennt.

---

## Was ist CONTEXTRA?

CONTEXTRA ist lokales DSGVO-RAG auf einem transaktionalen, offline-fähigen Rust-Speicherkern, für B2B-OEM, Kanzleien, Kliniken und Mittelstand: deutsche und mehrsprachige Volltextsuche, optionale Vektoren, physisches Löschen (`Purged`). „DSGVO-RAG“ beschreibt das Ziel des Produkts, keine zugesagte Konformität.

**Oberste Priorität ist die saubere Löschkette ohne Reste** ([`D-224`](docs/entscheidungen/D-224-loeschkette-vor-physical-ai.md), Kriterien in [`SPEC §9.2.1`](docs/SPEC.md)). **Ist:** Diese Kriterien sind noch nicht vollständig nachgewiesen (offene Befunde in [`BACKLOG.md`](BACKLOG.md)). Was eine Löschung heute tut und was der Betreiber übernehmen muss: [`docs/BETRIEB-LOESCHUNG.md`](docs/BETRIEB-LOESCHUNG.md). Physical AI: zurückgestellt, keine Zusage.

Kernmerkmale:
- **Vollständig lokal & offline (`INV-EGRESS-1`):** Keine Cloud-Pflicht, kein offener Netzwerk-Port im Kern.
- **Deutsche & mehrsprachige Volltextsuche (`contextra-text`):** BM25 + `search_stoppable` mit deutschem Analyzer (`ß`→`ss`, Umlaute, Komposita-Zerlegung) und optionalem Feature `domain-vocabs`.
- **Vektorsuche (`contextra-vector`, `contextra-simd`, `contextra-infer-http`):** Flat/SQ8, HNSW und ACORN; lokale Embeddings (z. B. Ollama) optional, ohne Embedder arbeitet BM25-only degradiert weiter.
- **Gegen Prozessabsturz und Fehlerinjektion geprüfte Persistenz (`contextra-store`):** Eigener Speicher mit atomaren Commits und Fehlerinjektions-Tests (`C-01`, `C-06`). **Ist:** LSM mit `MFW5`-WAL, `SSTable V5` und `CSG2`-Segmenten (`STORE_FORMAT = 8`). **Ziel 1.0 (`D-211` `Single-Truth-8R`):** Reduktion auf `MFW5`-WAL + `SSTable V5` + `MANIFEST` v3 als einzige Wahrheit ohne `CSG2`/`ACT7`, Lethe/FADE-Compaction, ersetzbare `IndexCache`-Dateien (`Z-9`) und synchroner `0-tokio`-Kern; anschließend revidierte Abnahme `B-539` ([`D-207`](docs/entscheidungen/D-207-store-kern.md) §1.5, [`D-211`](docs/entscheidungen/D-211-single-truth-8r-architekturentscheid.md)).
- **Löschen & EU-Compliance:** **Ist:** physische Entfernung aus aktiven Dateien im `data_dir` und `contextra verify-erased`, mit den oben genannten offenen Befunden; keine Kryptolöschung, kein signierter Löschbeleg, kein Legal Hold, keine Löschung ganzer Collections. **Soll (1.0):** Subject-DEK-`CryptoShred`, Ed25519-`DeletionProof` und `LegalHold`. Alles nur innerhalb der Garantiegrenze.

---

## Ist-Stand im Code (Verifiziert / Statisch geprüft)

- **Rust-Bibliothek (`crates/contextra`):** Öffentliche Fassade (`Contextra`, `ContextraBuilder`, `open`, `ingest_path`, `search_text`, `recall`, `compact`, `compact_now`, `delete_source`, `erase_batch`, `resume_erasures`, `purge`, `change_passphrase`, `doctor`, `close`, `verify_erased`, `wal_inspect`, `wal_repair`; begrenzt auf ≤ 20 Methoden per `I-FAS-2`, `C-02`) sowie die freie Funktion `scan_bytes` (reine Bytesuche im `data_dir`). Baut mit Default-Features und mit `--no-default-features`.
- **CLI-Binary (`contextra` aus `crates/contextra-cli`):** `ingest`, `search`, `erase`, `delete`, `purge`, `verify-erased`, `doctor`, `wal inspect`, `mcp`, `--help`, `--version`.
- **Stdio-MCP-Server (`crates/contextra-mcp`):** 14 registrierte Tools in drei Rechte-Stufen (`C-03`; Standard: nur Lesen; `--allow-write`: Schreiben/Retire/Compact; `--allow-erase` + `confirm: true`: physisches `contextra_erase`).
- **Ingest (`crates/contextra-ingest`):** Einziger Chunker; `fmt-text` Default, Office-/E-Mail-Parser optional.
- **Bekannte Grenzen des heutigen Speicherkerns:** Verhalten bei 100.000 Dokumenten (RSS, Öffnungszeit, `B-511`) ist am HEAD noch nicht als Gate verifiziert (`C-04`). Nach einem Absturz kann in seltenen Fällen das Öffnen fehlschlagen (`B-511`). Die Ursache (`CSG2`/`ACT7`-Doppelpersistenz) wird mit **`O7 — Single-Truth-8R`** (`D-211`) entfernt und über die revidierte Abnahme `B-539` ([`D-207`](docs/entscheidungen/D-207-store-kern.md) §1.5) verifiziert (`C-01`).
- **Weitere Bausteine im Workspace (ohne Zusage):** `DeploymentProfile`, `SearchBudget`, `DegradedSignal`, `DecayFunction`, `DetMap` (`contextra-types`), `BootClock`/`DeadlineTimer` (`contextra-ports`/`contextra-sys`), `ACORN`/`SQ8` (`contextra-vector`), `search_stoppable` (`contextra-text`). (`contextra-graph`, `contextra-adapt` und `contextra-checkpoint` wurden per Tag `archive/graph-adapt-checkpoint-20261221` archiviert und aus dem Workspace entfernt.)

### Schnellstart (Build & Tests)

```sh
# Toolchain: Rust 1.89.0 (rust-toolchain.toml)
cargo check --workspace --all-targets --locked
cargo test -p contextra --locked
cargo test -p contextra-store --features fault-injection --test fault --locked
```

---

## Ehrliches Löschen & Garantiegrenze (`SPEC §9.2`, `D-101`, `D-203`)

- **`delete` (Bibliothek / MCP `contextra_delete`):** Logisches Ausblenden (Retire) ab `CommitSeq`; die Bytes bleiben auf der Platte. Weder `delete` noch eine Verdichtung (`compact`) entfernen sie verlässlich, das sichern nur `erase(…, Purged)` und `purge` zu.
- **Physische Bereinigung (`Purged`, Zielverhalten; offene Befunde in [`BACKLOG.md`](BACKLOG.md)):** `contextra erase` (Standard `--stage purged`; `contextra delete` ist die 0.x-Schreibweise), `Contextra::delete_source` und `Contextra::erase_batch` sollen Dokumente samt Vorversionen aus aktiven MemTables, SSTables, WAL- sowie Vektor-/Text-Segmenten im `data_dir` entfernen. Ein Erfolg ist nur die gemeldete Stufe `purged`; die Plattenprüfung dabei ist eine Stichprobe und sagt im verschlüsselten Store nichts aus. Zurückgezogene Quellen verschwinden nur dann fristgerecht, wenn ein Prozess den Fristlauf ausführt ([Anleitung](docs/BETRIEB-LOESCHUNG.md)).
- **Nachweis ohne Klartext:** `contextra erase <quelle> --report bericht.json` schreibt einen Bericht ohne Quellen und ohne Hashes (Position, Stufe, Zähler, Zeitstempel). Er ist nicht signiert. `contextra verify-erased <quelle> --data-dir <pfad> --json` prüft Löschbeleg und Bestand und nennt die Grundlage (`Exit 0` belegt gelöscht, `3` unbekannt, `7` vorhanden oder offen). `contextra verify-erased --bytes <folge>` sucht nur nach einer Bytefolge und belegt keine Löschung (`Exit 0` kein Treffer, `7` Treffer oder wegen Verschlüsselung nicht prüfbar). Unterbrochene Löschungen setzt `contextra erase --resume` fort; die Abnahme mit `SIGKILL` gegen das Release-Binary ist noch nicht vollständig grün (`B-1003`, `B-1004`).
- **Klare Grenzen:** Die Byte-Verifikation gilt ausschließlich für aktive Dateien im `data_dir`. Nicht erfasst sind Dateisystem-Journals (`ext4 jbd2`), Copy-on-Write-Snapshots (ZFS, btrfs, APFS, ReFS), SSD-/eMMC-Wear-Leveling, Swap, Core-Dumps, Prozessspeicher bis zur Freigabe, externe Backups oder Caches externer Inferenzdienste. Verschlüsselung ist keine Kryptolöschung: Eine alte Sicherung bleibt mit dem Schlüssel lesbar. Dies ist keine Rechtsberatung.

---

## Zielbild (Soll / Ziel, `SPEC §2.4`, `D-195`, `D-224`)

- **Zuerst:** Löschkette ohne Reste (`L-1` bis `L-9`, Gate A-9).
- **Release 1.0 (Verified Core & Compliance Bridge — Gate A):** Synchroner `0-tokio`-Speicherkern **`Single-Truth-8R`** (`D-211`, `D-207 §1.5`), samt `O_DIRECT` + S3-FIFO (`D-196`, Laufzeit-Kernel-Detection für Linux 5.15/6.8+), `INV-ENOSPC-1` + CoW-FS-Sperre und kaltem Neuladen nach Sync-Fehlern, SQ8-in-RAM + `f32`-Nachbewertung direkt aus `SSTable V5` + ARM64-NEON-`u8` (`D-201`), Pre-Scope-Retrieval + SQ8-Crossover (`D-202`), Subject-DEK-`CryptoShred` (`keys/subjects.kdb`) + Lethe/FADE-Compaction + Ed25519-`DeletionProof` v4 + PII-freies Audit-Log + `RetentionClass`/`LegalHold` + HPKE-Export + `mlock`-Vault + CRA-SBOM (`D-203`).
- **Release 1.1 (Physical-AI-Profil, C-ABI, Weltmodell und Kognition):** Zurückgestellt, keine Zusage (`D-224`).
- **Release 1.2 (Schatten-Adaptivität & Großskalierung — Gate C):** `contextra-adapt` (aktuell archiviert unter Tag `archive/graph-adapt-checkpoint-20261221`; Velocity-PI, JSD-CUSUM + Catoni-CUSUM, Cholesky-Discounted-LinUCB, FC-TS, IPS, Replicator — zwingend im Schattenmodus), DiskANN, RaBitQ, Konsolidierung Stufe 2 + GASP, `contextra-py`.

---

## Dokumentation

| Datei | Zweck |
| --- | --- |
| [`docs/SPEC.md`](docs/SPEC.md) | Einzige Master-Spezifikation (v10.3 — Löschkette zuerst) |
| [`docs/BETRIEB-LOESCHUNG.md`](docs/BETRIEB-LOESCHUNG.md) | Löschung im Betrieb: Ist-Stand, Garantiegrenze, Betreiberpflichten, Alarme |
| [`docs/SPEC-IMPL-8R.md`](docs/SPEC-IMPL-8R.md) | Technische Implementierungsspezifikation für `O7 — Single-Truth-8R` (Release 1.0) |
| [`BACKLOG.md`](BACKLOG.md) | Regeln und Verträge über mehrere Crates; offene Arbeit steht je Crate in dessen `BACKLOG.md` |
| [`docs/WORKSPACE_MAP.md`](docs/WORKSPACE_MAP.md) | Automatisch generierte Crate-, Abhängigkeits- und Feature-Karte |
| [`docs/ENTSCHEIDUNGEN.md`](docs/ENTSCHEIDUNGEN.md) | Entscheidungsregister Rev. 26 (`D-180` bis `D-226`, ältere Kennungen als Verzeichnis) |
| [`D-211`](docs/entscheidungen/D-211-single-truth-8r-architekturentscheid.md) | Finaler Speicherkern-Entscheid `O7 — Single-Truth-8R`, VoI-Stufenpfad & dreistufige Eskalation |
| [`D-207`](docs/entscheidungen/D-207-store-kern.md) | Revidierte Abnahmeregeln (§1.5) und Zielentwurf des bedingten Fallbacks Format 9S |
| [`docs/research/INDEX.md`](docs/research/INDEX.md) | Verzeichnis der Recherchen (informativ) |
| [`CLAUDE.md`](CLAUDE.md) | Arbeits- und Code-Regeln für Entwicklung und LLM-Sessions |
| [`tools/README.md`](tools/README.md) | Leitfaden für Benchmarks, Gates und Audit-Skripte |

---

## Lizenz

Doppelt lizenziert unter `AGPL-3.0-only OR LicenseRef-Contextra-Commercial`: [GNU AGPLv3](LICENSE) oder kommerzielle Lizenz nach gesonderter Vereinbarung ([`COMMERCIAL.md`](COMMERCIAL.md)).
