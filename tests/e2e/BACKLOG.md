# Backlog: `contextra-e2e`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-e2e --locked` (mit `--features acceptance`), danach `cargo clippy` nur für dieses Crate (`-p contextra-e2e`).
- **Änderungen wirken auf:** der Release-Freigabe.
- **Neue Kennungen:** `B-1000` bis `B-1049`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1005` | P2 | **Testplan `T-01` bis `T-12`** (`tests/e2e/tests/acceptance_t01_t12.rs`, unter `#![cfg(feature = "acceptance")]`): 8 automatisierte E2E-Abnahmetests gegen das Release-Binary implementiert (`t01_sofortige_lesesperre_nach_delete_und_erase_gated`, `t02_rohdatei_vektor_utf16_und_hash_forensik`, `t04_mcp_verschluesselt_erase_und_sigkill`, `t05_inventar_fremddatei_und_hardlink_exit_7`, `t06_derived_policy_cli_und_mcp`, `t09_regulated_profile_und_doctor_exit_7`, `t10_deletion_proof_v4_verify_proof_exit_0_und_exit_8`, `t12_exit_code_matrix_und_vmlck_haertung`). Offen: Ausführung gegen das fertige Release-Binary (nach Integration von `AP7`: `verify-proof`, `--proof-out`, `doctor --json` mit `store_id` & `proof_verifying_key`) sowie verbleibende Betriebsprüfpunkte (Uhr-Manipulation, Restore-Drill, `derived_from`-Anlage per CLI/MCP sobald exponiert). | `AP7` + Release-Binary-Lauf | `L-9` | Ungeprüft |
| `B-1002` | P2 | E2E-Abnahmetests für `verify-proof` (externer Ed25519-Verifier), `LegalHold` → `EraseStage::Restricted` (Exit `10` / `ErasureException::LegalHold`), HPKE-Export/Import-Roundtrip und eindeutige CLI-Semantik (`delete` Retire vs. `erase --stage purged`) ergänzen. | `B-851` | `D-203` | Soll |
| `B-1003` | P2 | Abnahme der Löschkette, Rest: `tests/erasure.rs` ist grün (2026-12-24, fünf Tests, `D-226`). Offen: Matrix an jeder Schreib- und Entfernungsstelle (`contextra-engine/tests/erase_crash.rs`), Weg über die Fassade, verschlüsselt über MCP, Vektoren und Ableitungen. | — | `D-222`, `D-226` | Verifiziert |
| `B-1004` | P2 | `tests/erasure.rs` Laufzeit-Fix & Multi-Encoding-Forensik umgesetzt (`AP8`): Großer 12-MiB-Füllkorpus bleibt in `prepare_cli`/`prepare_encrypted`/`prepare_mcp` (echte SSTables), aber `restart_and_compact` nutzt einen kompakten 64-KiB-Nachlade-Korpus (`compact_probe_corpus`, vor den SIGKILL-Schleifen einmal angelegt → spart 20×12 MiB Neu-Ingest bei unveränderter SIGKILL-Abdeckung). `assert_absent` prüft jetzt via `raw_occurrences_multi_encoding` (Boyer-Moore-Horspool + reines Rust-SHA-256) auf UTF-8 exakt/lowercase, UTF-16LE, UTF-16BE, ungesalzenen SHA-256-Digest (32 Rohbytes) und IEEE-754-`f32`-LE-Vektorbytes inkl. Positiv-/Negativkontrolle (`b1004_multi_encoding_scanner_positivkontrolle`). Offen: Laufzeit- und Grün-Verifikation gegen das Release-Binary. | Release-Binary-Lauf | `B-1003` | Ungeprüft |

## Wissen für Änderungen

- Läuft nur mit `--features acceptance` gegen `target/release/contextra`. Ohne das Feature läuft kein Test.
- Vorher bauen: `tools/cc/iso.sh cargo build --release --locked -p contextra-cli`.
- `tests/erasure.rs` nutzt 12 MiB Füllkorpus für den initialen SSTable-Flush und einen kompakten 64-KiB-Korpus (`compact_probe_corpus`) in `restart_and_compact`; mit `--test-threads=1` im Hintergrund starten.
- `tests/acceptance_t01_t12.rs` ist über `#![cfg(feature = "acceptance")]` gegatet (kein `[[test]]`-Eintrag nötig, kompiliert ohne `--features acceptance` leer).
- Gesucht wird mit `str::contains` (UTF-8) und Boyer-Moore-Horspool (`contains_bytes`, UTF-16LE/BE, SHA-256, `f32`-LE): Eine naive Fensterschleife kostete im Debug-Testlauf über 30 CPU-Minuten.
- Verschlüsselt ist eine Bytesuche ohne Aussage; dort prüft der Test Beleg, `basis` und Suche (`D-226`).
