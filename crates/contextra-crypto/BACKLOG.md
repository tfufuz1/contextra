# Backlog: `contextra-crypto`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-crypto --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-crypto`).
- **Änderungen wirken auf:** `store`, `engine`.
- **Neue Kennungen:** `B-300` bis `B-349`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-49a` | P2 | Trait `KeyProvider::secret(&self, ctx: &KeyResolveContext<'_>) -> Result<SecretString, ContextraError>` mit `SameDevicePolicy`, `PassphraseProvider`, `CredentialFileProvider` (fd-geprüft, max. 4 KiB) und `CallbackKeyProvider`. Je Ablehnungsgrund aus `D-191` Nr. 3 ein roter Test. Gleiche Bytes aus Datei und Passphrase, unter Windows meldet der Dateianbieter `CapabilityUnsupported`. Vertrag: Wurzel, `B-49`. | — | `D-191` | Soll |
| `B-53d` | P4 | `API.md` ist veraltet: aus dem Code neu schreiben oder entfernen und auf Rustdoc verweisen. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- `KeyManager::change_passphrase` (`src/keys_file.rs`) verpackt nur den DEK neu und ist vorhanden.
- `keys.hdr` ist Plattenformat: Änderung nur zusammen mit `B-22`.
