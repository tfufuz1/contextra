# AGENTS.md — `contextra-crypto`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-crypto` |
| Ring / Klasse | Ring 0 / A |
| Reife (Manifest) | beta |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-ports`, `contextra-types` |
| Features (`Cargo.toml`) | `cloud-egress-guard`, `default`, `legacy-erasure`, `test-utils` |
| Detailspezifikation | `docs/contextra-crypto-spezifikation.md` (SPEC-CRYPTO-001 v1.0) |
| Testbefehl | `cargo test -p contextra-crypto --locked` |

## Zweck und Module
`aead` (`seal_record_with_nonce`, `open_record`), `dek` (`Dek`), Schlüsseltypen (`SecretKey`, `Secret`, `VolatileEncryptionKey`, `UnitKey`), Integritätsketten, Egress-Verschlüsselung und HMAC. Features u. a. `cloud-egress-guard`, `legacy-erasure`, `test-utils`.

## Harte Regeln
- **INV-CRYPTO-CONSTANT-TIME-1:** Alle Vergleiche von Hashes, Schlüsseln und Tags laufen über `subtle::ConstantTimeEq`. Kein `==` auf Geheimnisse.
- **INV-CRYPTO-ZEROIZE-1:** Alle Schlüsseltypen implementieren `ZeroizeOnDrop`. `Debug` und `Display` zeigen `[REDACTED]`.
- Eigene Krypto-Konstruktionen sind verboten. Nur geprüfte Primitive aus etablierten Crates.
- Nonce-Wiederverwendung wird durch AES-GCM-SIV abgefedert, gilt aber nicht als erlaubt. Nonce-Erzeugung und -Verwaltung sind dokumentiert und getestet.
- Keine rechtlichen Compliance-Aussagen im Code oder in der Doku (Nicht-Ziel laut README).
- Jede Änderung an Schlüsselformaten ist ein Migrationsfall. Testvektoren und Round-Trip-Tests erweitern.
- Fehlermeldungen dürfen keine Schlüsselinformationen preisgeben.

## Verifikation
- `cargo test -p contextra-crypto --locked`
- `cargo clippy -p contextra-crypto --all-targets -- -D warnings`
- `cargo bench -p contextra-crypto` (zwei Benchmark-Dateien in `benches/`)
- `cargo deny check`

## Fachliche Schwerpunkte
Schlüsselableitung mit Domänentrennung (HKDF-Labels), Argon2-Parameterwahl, Testvektoren aus RFCs, Seitenkanal-Bewusstsein.

## Optimierungsfokus
Wiederverwendung von Cipher-Instanzen; Vermeidung unnötiger Kopien geheimer Daten; LRU-Caching nur mit Zeroize der Einträge.

## Bekannte Befunde
- Keine am HEAD offen.
