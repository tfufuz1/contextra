# AGENTS.md — `contextra-crypto`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`/TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Crate-spezifische Sync- & Governance-Regeln. Ergänzen `/AGENTS.md` und `/CLAUDE.md`.
> Norm-Rangfolge (`docs/SPEC.md` §2): `docs/SPEC.md` (MSA v3.2) → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am HEAD → `SPEC.md` (Crate).

| Merkmal | Wert |
| --- | --- |
| Pfad / Ring / Klasse / Reife | `crates/contextra-crypto` / Ring 0 / A / beta |
| Unsafe | verboten (`#![forbid(unsafe_code)]`) |
| Interne Abhängigkeiten (`docs/SPEC.md` §3.1) | `contextra-ports`, `contextra-types` |
| Features (`Cargo.toml`, SOLL) | `default = []` (nach `F1.1` Rückbau von `legacy-erasure`, `test-utils`, `cloud-egress-guard`) |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra-crypto --locked` (Fallback: `RUSTUP_TOOLCHAIN=stable`) |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (Live-Board, Blocker, Handoffs)
3. `API.md` (nur bei Änderungen an `pub`-API, Features oder `MFW3`-Format)
4. `SPEC.md` (nur relevante `DEC-xx`, Invarianten §4, Schnittstellentabelle §5)
5. `PLAN.md` (nur dein zugewiesenes `WP-xx` + Disjunktheitstabelle)
6. Erst danach gezielt `src/`-Dateien per `rg` / Line-Range lesen.

## 2. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update (im selben PR) |
| --- | --- |
| `pub`-Item, `lib.rs`-Re-Exports, `Cargo.toml` (Features/Deps), `MFW3`/HKDF-Format | `API.md` |
| Interne Module, Invarianten (`Zeroize`, `ConstantTimeEq`), Fehlermodell | `SPEC.md` |
| WP-Abschluss, Split, Scope-Änderung oder neue Schwachstelle | `PLAN.md` **und** `STATUS.md` |
| Neue Architekturentscheidung | Neue `DEC-xx` (fortlaufend) in `SPEC.md` §1 |

## 3. Harte Regeln
- **Rückbau-Disziplin (`D-29`, `F1.1`):** Reduktion auf ~800 LOC (`KeyManager` + `WalHmac`/`IntegrityVerifier`/`verify_wal_chain_completeness`). Keine `ed25519-dalek` (`RUSTSEC-2026-0620`), `lru` (`RUSTSEC-2026-0253`) oder `bincode` (`RUSTSEC-2025-0141`).
- **`INV-CRYPTO-CONSTANT-TIME-1`:** Jeder Tag-/HMAC-Vergleich läuft über `subtle::ConstantTimeEq`. Kein `==` auf Geheimnisse oder MACs.
- **`INV-CRYPTO-ZEROIZE-1`:** Alle Schlüsselpuffer nutzen `Zeroizing<[u8; 32]>` / `ZeroizeOnDrop`; `Debug` zeigt `***REDACTED***`.
- **Keine eigene Krypto & keine Secrets in Errors:** Nur geprüfte Primitive (`aes-gcm-siv`, `hkdf`, `hmac`, `sha2`); Fehlermeldungen enthalten niemals Schlüssel- oder Klartextdaten.
- **Zero-Panic & kein `unsafe`:** `#![forbid(unsafe_code)]`, keine `unwrap`/`expect`/`panic!`/Slice-Indexierung `[]` im Produktionscode.

## 4. Definition of Done (DoD)
1. Code im zugewiesenen `WP`-Scope sauber implementiert.
2. `cargo fmt --all --check`, `cargo clippy -p contextra-crypto --all-targets -- -D warnings`, `cargo test -p contextra-crypto --locked` und `cargo deny check` grün.
3. Bei `pub`-Änderung: `cargo test -p contextra-store --locked` und `cargo check -p contextra-mcp --locked` grün.
4. `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md` gemäß Trigger-Matrix synchronisiert.
5. Ehrlicher Prüfbericht (ausgeführte vs. nicht ausgeführte Checks).
