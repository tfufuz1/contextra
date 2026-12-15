<img width="3168" height="1344" alt="CONTEXTRA Banner" src="https://github.com/user-attachments/assets/443fa9d1-7b8f-4ffe-aa61-46e85f5a414a" />

<p align="center"><b>CONTEXTRA</b></p>
<p align="center"><i>Lokale, eingebettete Wissens- und Retrieval-Engine in Rust: deutsche Volltextsuche, optionale Vektoren, crash-sichere Datenhaltung und verifizierbares physisches Löschen.</i></p>

---

> **Projektstand (Stand 2026-12-14, `HEAD 514dd2537bc1`):** CONTEXTRA befindet sich in aktiver Entwicklung vor Version 1.0. Die verbindliche Spezifikation steht in [`docs/SPEC.md`](docs/SPEC.md), die priorisierte Arbeitsliste in [`BACKLOG.md`](BACKLOG.md) und die automatisch generierte Crate-Karte in [`docs/WORKSPACE_MAP.md`](docs/WORKSPACE_MAP.md). Nachfolgend wird strikt zwischen **Ist-Stand im Code** und **Soll / Ziel für 1.0** getrennt.

---

## Was ist CONTEXTRA?

CONTEXTRA ist eine eingebettete Wissensschicht für B2B-Softwareprodukte (OEM-Engine) und lokale KI-Assistenten:

- **Vollständig lokal & offline:** Keine Cloud-Pflicht, kein offener Netzwerk-Port im Kern.
- **Deutsche Volltextsuche (`contextra-text`):** BM25 mit deutschem Analyzer (Faltung `ß`→`ss`, Umlaute, Komposita-Zerlegung).
- **Optionale Vektorsuche (`contextra-vector`, `contextra-infer-http`):** Anbindung lokaler oder OpenAI-kompatibler Embedding-Endpunkte (z. B. Ollama); ohne Embedder arbeitet die Suche als BM25-only weiter.
- **Crash-sichere Persistenz (`contextra-store`):** Eigenes LSM-Backend mit `MFW5`-WAL, atomarer `CommitSeq`, `CSG2`-Segmenten (`STORE_FORMAT = 8`) und Fehler-Injektions-Tests.
- **Ehrliches, verifizierbares Löschen:** Physische Entfernung aus den aktiven Dateien im `data_dir` samt byteweisem Prüfbefehl (`contextra verify-erased`) und klar dokumentierter Garantiegrenze.

---

## Ist-Stand im Code (Verifiziert / Statisch geprüft)

- **Rust-Bibliothek (`crates/contextra`):** Öffentliche Fassade (`Contextra`, `ContextraBuilder`, `open`, `ingest_path`, `search_text`, `delete_source`, `purge`, `verify_erased`). Baut mit Default-Features und mit `--no-default-features` (ohne HTTP-Embeddings).
- **CLI-Binary (`contextra` aus `crates/contextra-cli`):** Vorhandene Unterbefehle sind `ingest`, `search`, `delete`, `verify-erased`, `mcp`, `--help`, `--version`.
- **Stdio-MCP-Server (`crates/contextra-mcp`):** 12 registrierte Tools in drei Rechte-Stufen (Standard: nur Lesen; `--allow-write`: Schreiben/Retire; `--allow-erase` + `confirm: true`: physisches `contextra_erase`).
- **Ingest (`crates/contextra-ingest`):** Strukturierter Chunker und Format-Features (`fmt-text` Default; `fmt-docx`, `fmt-pdf`, `fmt-email` optional).

### Schnellstart (Build & Tests)

```sh
# Toolchain: Rust 1.89.0 (rust-toolchain.toml)
cargo check --workspace --all-targets --locked
cargo test -p contextra --locked
cargo test -p contextra-store --features fault-injection --test fault --locked
```

---

## Ehrliches Löschen & Garantiegrenze (`SPEC §5.2`, `D-101`)

- **`delete` (Bibliothek / MCP `contextra_delete`):** Logisches Ausblenden (Retire) ab `CommitSeq`; Bytes bleiben bis `erase`/`compact` auf der Platte.
- **Physische Bereinigung (`Purged`):** `contextra delete` (CLI) und `Contextra::delete_source` entfernen Dokumente samt Vorversionen aus aktiven MemTables, SSTables, WAL- sowie Vektor-/Text-Segmenten im `data_dir`. Kann `Purged` nicht erreicht werden, wird ein Fehler gemeldet — nie ein stiller Erfolg.
- **Nachweis ohne Klartext:** `contextra delete <quelle> --report bericht.json` schreibt einen Bericht (Quellen-Hash, Stufe, Zähler, Zeitstempel); `contextra verify-erased <quelle-oder-text> --data-dir <pfad> --json` prüft `data_dir` byteweise (`Exit 7` bei Funden, `Exit 0` bei 0 Treffern).
- **Klare Grenzen:** Die Garantie gilt ausschließlich für aktive Dateien im `data_dir`. Nicht erfasst sind Dateisystem-Journals, Copy-on-Write-Snapshots (ZFS, btrfs, APFS, ReFS), SSD-Wear-Leveling, Swap, Core-Dumps, externe Backups oder Caches externer Inferenzdienste. Eine rechtliche Prüfung ersetzt das nicht.

---

## Zielbild (Soll / Ziel, 1.0 Kern und 1.1 Robotik-Profil, `D-195`)

Noch **nicht** vollständig umgesetzt und im [`BACKLOG.md`](BACKLOG.md) priorisiert:

- **Lieferform:** B2B-OEM-Engine als Rust-Bibliothek plus CLI und Stdio-MCP (`D-171`). Die C-ABI folgt mit 1.1 (`D-190`).
- **Robotik und Physical AI (1.1):** Suche mit Frist, Beobachtungen mit Herkunft, Start ohne Passphrase-Eingabe (`D-180`, SPEC §8). Davon ist noch nichts umgesetzt. Contextra ist nie Teil eines Regelkreises.
- **Plattenformat:** `STORE_FORMAT = 8` ist umgesetzt. Ab 1.0 gilt Migrationspflicht (`D-175`).
- **Plattformen & Messwerte (Ungeprüft):** Scharf geschaltete Windows-/macOS-CI sowie belastbare Gesamtmessung auf dem Referenzgerät R1 (Ziele bei 100.000 Chunks × 384 d: RSS ≤ 512 MiB / Pflicht ≤ 1 GiB, Kaltstart ≤ 2 s / Pflicht ≤ 5 s, BM25 p50 ≤ 10 ms / p95 ≤ 30 ms).
- **Lizenz vor 1.0:** Geplante Umstellung auf Dual-Licensing (**AGPLv3 + kommerzielle OEM-Lizenz**, `D-172`). Aktuell deklariert `Cargo.toml` noch `MIT OR Apache-2.0`.

---

## Dokumentation

| Datei | Zweck |
| --- | --- |
| [`docs/SPEC.md`](docs/SPEC.md) | Einzige Master-Spezifikation (v7.2) |
| [`BACKLOG.md`](BACKLOG.md) | Regeln und Verträge über mehrere Crates; offene Arbeit steht je Crate in dessen `BACKLOG.md` |
| [`docs/WORKSPACE_MAP.md`](docs/WORKSPACE_MAP.md) | Automatisch generierte Crate-, Abhängigkeits- und Feature-Karte |
| [`docs/ENTSCHEIDUNGEN.md`](docs/ENTSCHEIDUNGEN.md) | Entscheidungsregister (ab `D-180`, ältere Kennungen als Verzeichnis) |
| [`CLAUDE.md`](CLAUDE.md) | Arbeits- und Code-Regeln für Entwicklung und LLM-Sessions |
| [`tools/README.md`](tools/README.md) | Leitfaden für Benchmarks, Gates und Audit-Skripte |
