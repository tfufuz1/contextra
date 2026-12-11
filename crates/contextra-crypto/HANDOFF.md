# HANDOFF `contextra-crypto`

Stand: **11.12.2026, 16:12 Uhr**, `main` nach Commit `46d1d580e` (plus dem Commit dieser Datei).
Rang: informativ (Arbeitsnotiz). Normativ bleiben SPEC, Register und `PLAN.md`.

## 1. Was in dieser Sitzung erledigt wurde

| Commit | PLAN-Schritt | Änderung |
| --- | --- | --- |
| `7a55fd6a1`, `eebeebd87` | 6 (RP-4) | Toter Code entfernt: `wal_completeness.rs` + `tests/wal_completeness_tests.rs`, Abhängigkeit `subtle` (auch aus `Cargo.lock`), `integrity_key`, `export_dek`, `emergency_wipe`, `try_new_random_salt`, Alias `CryptoKey`. `KeyManager` hält den Cipher direkt (kein `wiped`-Flag, kein `OnceLock`, kein `ensure_not_wiped`); `derive_file_key` baut über `from_key`. `tests/arch` Entfernungsliste erweitert (rot geprüft). `API.md`, `README.md`, `mutants-guarantees.toml` (G3 entfallen) angepasst. |
| `d1cb4318a` | 8 (R-3) | `tests/arch`: `check_osrng_allowlist` + `OSRNG_ALLOWLIST`, Test `r3_osrng_nur_in_allowlist`, Selbsttest `r3_osrng_gate_erkennt_verstoesse_und_veraltete_eintraege`. Rot-Probe fand `store/src/key_source.rs` (legitim, Löschkern) → in der Liste. Nebenbei Clippy `items_after_test_module` in `tests/arch/src/lib.rs` behoben. |
| `19b4022b0` | 7 (F1.6) | `KeyManager::try_new(&str, salt)` nur noch unter `cfg(any(test, feature = "test-utils"))`, Ableitung byte-identisch. `try_new_argon2id` privat. Feature `test-utils` in `crypto`; aktiviert per Selbstreferenz (dev-dep), im `store` nur als dev-dependency, im Fuzz-Crate. CI „Release Feature Boundary“ prüft jetzt auch `test-utils`. |
| `c44c8d3de` | 9 | Prozessnotizen (`STAND`, `SESSION`, `ANCHOR`, `REVIEW-PASS`, `AI-NOTE`) entfernt; Modulköpfe `crypto.rs`/`lib.rs` sachlich korrigiert. Keine Aufteilung (Produktionsteil ≈ 420 Zeilen). |
| `46d1d580e` | 8 (Register) | `D-152` in `docs/entscheidungen/06-rev13-entscheidungen.md` + Index: Schlüsselzufall nur aus `OsRng`, Allowlist. Freigabe durch den Nutzer erteilt. |

## 2. Geprüft / nicht geprüft

- Grün: `cargo test -p contextra-crypto` (31 + 41 + 1 Doctest), beide Clippy-Läufe (`-D warnings` und Zero-Panic `-F …`), `cargo doc -D warnings`, `store`-Tests `sealed_blob`, `csg2`, `mfw5` (lib) und `core` `golden`/`csg2_format`, Arch-Tests außer `d94`.
- **Rot, nicht von hier:** `tests/arch` `d94_from_wire_allowlist_gilt` (`engine/src/collection/mod.rs:181`, `search/scope.rs:93`, schon am HEAD rot); Integrationstests `contextra-engine` kompilieren nicht (laufender Engine-Umbau); `contextra-vector` kompiliert im Arbeitsbaum nicht (fremde, nicht committete Änderungen).
- **Nicht ausgeführt:** Loom (`tests/integration.rs`), Fuzz `decrypt_fuzz`, voller `cargo test --workspace`.

## 3. Nächste Schritte (Reihenfolge)

1. **Schritt 10** (`P6.1`): Kommentar `store/src/lsm/recovery.rs:45` (`SALT`/`KDF`) und `store/src/manifest/tests.rs:785` (schreibt noch `SALT`) bereinigen; Ablehnungstest „verschlüsselt ohne `keys.hdr` ⇒ `UnsupportedStoreVersion`“ (`D-92`) prüfen/ergänzen. **Achtung:** `recovery.rs` und `recovery_tests.rs` wurden am 11.12. parallel von einer anderen Sitzung bearbeitet – vorher `git status` prüfen.
2. **Schritt 5:** `cargo bench -p contextra-crypto -- argon2id_derive` auf R1; Gate ≤ 1 s, sonst m = 32 MiB (Parameter stehen in `keys.hdr`, bestehende Stores bleiben lesbar).
3. **Schritt 11:** Windows-/macOS-Runner für Rechte-Test `install.key`/`keys.hdr`.
4. **Schritt 12:** nach `store` `P3`: `derive_file_key` für `.csg`-Segmente nutzen, `T-ENC-1`.

## 4. Notizen für den Nachfolger

- **Parallele Sitzungen:** Andere Sitzungen arbeiten gleichzeitig im Repo und im gemeinsamen `target/` (es wurde mitten im Build geleert). Eigenes Zielverzeichnis nutzen: `CARGO_TARGET_DIR=$HOME/.cache/ctx-crypto-target`. **Nicht** unter `/tmp` (tmpfs 4,9 GB, lief voll).
- **Nur eigene Dateien committen:** `git add <pfade>`; `cargo fmt --all` nicht blind (formatiert fremde Dateien), lieber `cargo fmt -p contextra-crypto`. `Cargo.lock` enthielt fremde Änderungen; die eigene Zeile wurde gezielt per `git hash-object`/`update-index` committet.
- **`D-151`** ist in mehreren PLANs für RF-1 (`store_format` 6 vs. 7) vorgemerkt, aber im Register noch nicht definiert (`docs_consistency` K1). Darum wurde `D-152` vergeben.
- **Compile-fail-Doctest für `try_new` geht nicht:** Durch die Selbstreferenz mit `test-utils` ist das Feature auch in Doctests aktiv. Der Schutz ist `cfg` + CI-Gate „Release Feature Boundary“.
- **`try_new` bleibt nötig:** Golden-Fixtures im `store` (`tests/core/format_golden_compat.rs`, `csg2_format.rs`) hängen an der HKDF-Ableitung `b"contextra-aes-256-gcm-key"`; nicht ändern (Formatänderung, Rückfrage).
- **Öffentliche API jetzt:** `KeyManager::{open, derive_file_key, encrypt_auto_nonce, decrypt_auto_nonce, encrypt_with_nonce_and_aad, decrypt_with_nonce_and_aad}`, `KdfParams`, `KeysHeader`, `SecretString`, `hkdf_expand`, `ledger_mac`, `InstallKey`, `keys_file::{create, unlock, change_passphrase}`, `CryptoError`. 20 `pub fn`.
- `docs_consistency.py` meldet 50 bereits bestehende Befunde, darunter für `crypto`: K2 `tools/cc/unused_deps.sh` (Verweis jetzt aus PLAN §12 entfernt), K6 fehlendes Gegenstück in `ports/PLAN.md` §14.
- `tests/arch/PLAN.md` ist noch nicht um die `OsRng`-Allowlist und die Entfernungsliste ergänzt (Datei hatte fremde, nicht committete Änderungen).
