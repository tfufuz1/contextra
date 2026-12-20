# Mitwirken an Contextra (`CONTRIBUTING.md`)

> **Status (2026-12-20):** Entwurf im Rahmen von `WP-G`. Verbindliche Freigabe externer Pull Requests und CLA-Automatisierung erfolgen erst nach Abschluss der rechtlichen Prüfung (`docs/rechte/ANWALTSAUFTRAG.md`).

Vielen Dank für dein Interesse an Contextra. Bitte beachte die folgenden Arbeitsregeln aus [`CLAUDE.md`](CLAUDE.md) und [`BACKLOG.md`](BACKLOG.md):

## 1. Lokaler Arbeitsablauf

- **Toolchain:** Rust `1.89.0` (`rust-toolchain.toml`). Abhängigkeitsbefehle immer mit `--locked`.
- **Speicher:** Cargo-Läufe auf dem Entwicklungsrechner einzeln über `tools/cc/iso.sh <befehl>` starten.
- **Branches/Commits:** Im Haupt-Repository gelten die Regeln in `CLAUDE.md`; Änderungen sollen klein, fokussiert und mit den jeweiligen Tests versehen sein.
- **Code-Regeln (`docs/SPEC.md` §4):**
  - Kein `unwrap`, `expect`, `panic!`, `todo!`, `unreachable!` oder Indexierung per `[]` im Produktionscode (`-F` in Clippy verbietet auch `#[allow]`).
  - `unsafe` ausschließlich in `contextra-sys` und `contextra-simd`, jeder Block mit `// SAFETY:`.
  - Determinismus über `Clock`, `Rng` und `DetMap`/`DetSet`.
- **Prüfungen vor einem PR:**
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets --locked -- -D warnings`
  - `cargo test -p <betroffenes-crate> --locked`
  - `python3 tools/checks/docs_consistency.py`
  - `python3 tools/checks/erasure_gates.py`

## 2. Lizenz und Rechteübertragung (CLA)

- Aktuell steht das Repository unter `MIT OR Apache-2.0` (`Cargo.toml`, `LICENSE-MIT`, `LICENSE-APACHE`).
- Vor einer künftigen Umstellung auf Dual-Licensing (`B-30`: AGPLv3 + kommerzielle OEM-Lizenz) wird ein Contributor License Agreement (`docs/rechte/CLA-ENTWURF.md`) erforderlich sein. **Ohne unterzeichnetes CLA (nach Anwaltsfreigabe) werden keine externen Code-Beiträge übernommen.**

## 3. Transparenz für KI-generierte Beiträge

Beiträge, die ganz oder teilweise mithilfe von KI-/Agentenwerkzeugen erstellt wurden, **müssen** in der PR-Beschreibung bzw. Commit-Nachricht offengelegt werden (Werkzeug/Anbieter, Umfang, menschliches Review). Die Urheberrechts- und Lizenzbedingungen des jeweiligen Anbieters sind einzuhalten.

## 4. Sicherheitslücken

Bitte melde Sicherheitslücken niemals als öffentliches Issue, sondern gemäß [`SECURITY.md`](SECURITY.md).
