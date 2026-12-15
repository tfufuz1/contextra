# D-191 — Austauschbare Schlüsselquelle für unbeaufsichtigten Start

**Status:** Angenommen, Umsetzung `B-49` · **Ergänzt:** `D-173` · **SPEC:** §8.6

## Kontext
Ein verschlüsselter Store öffnet nur mit Passphrase (`with_encryption_passphrase`, `KeyManager::unlock`). Nach einem Stromausfall müsste ein Mensch sie eingeben oder sie läge im Klartext im Startskript.

## Optionen
- **A: TPM-, OP-TEE- und Keystore-Anbindung im Kern.** Verworfen für 1.0: C-Abhängigkeiten, je Plattform anders, ohne Zielgerät nicht prüfbar.
- **B: Neuer Schlüsseltyp in `keys.hdr`.** Verworfen: Formatänderung ohne Gewinn.
- **C: Schmaler Port, der ein Geheimnis liefert. Die Hardware-Bindung übernimmt das Betriebssystem.** Gewählt.

## Entscheidung
1. **Trait und Kontext in `contextra-crypto`:**
   - `pub enum SameDevicePolicy { Allow, Warn, Reject }`
   - `pub struct KeyResolveContext<'a> { pub data_dir: &'a Path, pub same_device: SameDevicePolicy }`
   - `pub trait KeyProvider: Send + Sync { fn secret(&self, ctx: &KeyResolveContext<'_>) -> std::result::Result<SecretString, contextra_types::ContextraError>; }` (liefert direkt `ContextraError`, da `CryptoError` kein `CapabilityUnsupported` oder `PolicyViolation` kennt und `contextra-crypto` bereits von `contextra-types` abhängt). Das Geheimnis durchläuft unverändert Argon2id und `keys.hdr`, das Format bleibt gleich.
2. **Lieferumfang:** `PassphraseProvider`, `CredentialFileProvider` und `CallbackKeyProvider` (Closure `Fn() -> Result<SecretString, ContextraError> + Send + Sync` für OEM-Anbindungen an DPAPI, PKCS#11 oder Keyrings ohne Kern-Abhängigkeiten). `CredentialFileProvider` liest ein Geheimnis von mindestens 32 Zufallsbytes (64 Hex-Zeichen) aus einer Datei, die erst zur Laufzeit existiert (empfohlen unter Linux: per `systemd-creds` verschlüsseltes Credential mit TPM2-Bindung).
3. **TOCTOU-feste Fail-closed-Prüfung in `CredentialFileProvider` (ohne `unsafe`):**
   - Existierenden Vorfahren von `data_dir` bestimmen und kanonisieren.
   - Credential-Datei öffnen und **auf dem offenen `File`-Deskriptor** `file.metadata()` prüfen: reguläre Datei (`is_file()`), Rechte für Gruppe oder andere verboten (`mode & 0o077 == 0`), Gerätevergleich (`dev()`) gegen `data_dir`.
   - Kanonischen Pfad der Datei gegen den kanonischen `data_dir`-Pfad prüfen (innerhalb von `data_dir` → `PolicyViolation`).
   - Lesen auf maximal 4 KiB begrenzen (`take(4096)`), genau einen abschließenden Zeilenumbruch (`\r\n` oder `\n`) entfernen, mindestens 32 Zufallsbytes erzwingen.
   - Liegt die Datei auf demselben Gerät wie `data_dir`: `Allow` gestattet, `Warn` (`Edge`) protokolliert eine Warnung, `Reject` (`Regulated`) verweigert mit `PolicyViolation`.
4. **Geheimniswechsel an der Fassade:** `Contextra::change_passphrase(&self, old: &dyn KeyProvider, new: &dyn KeyProvider) -> Result<(), ContextraError>` nutzt das vorhandene `KeyManager::change_passphrase` und verpackt nur den DEK neu; Daten bleiben unberührt.
5. Kein stiller Rückfall auf unverschlüsselt oder auf eine andere Quelle.
6. Der Schlüssel kommt nie aus einer Umgebungsvariablen der Bibliothek, nie ins Log und nie in eine Fehlermeldung.
7. **Notfallzugang:** Der Betreiber sichert das erzeugte Geheimnis offline, bevor er es an ein TPM bindet. Auf Ersatzhardware öffnet `PassphraseProvider` den Store damit. Ein zweiter Umschlag in `keys.hdr` ist unnötig. Beide Anbieter liefern für dasselbe Geheimnis dieselben Bytes. Vor einem Wechsel nach Nr. 4 wird zuerst das neue Geheimnis gesichert, die alte Sicherung gilt danach nicht mehr.
8. **Windows:** `PassphraseProvider` und eigene Umsetzungen von `KeyProvider` gehen wie unter Linux, etwa mit einem Geheimnis aus DPAPI. `CredentialFileProvider` meldet `CapabilityUnsupported`, solange Rechte und Gerät dort nicht geprüft werden können. Er überspringt keine Prüfung.

## Grenzen
Die Gerätebindung schützt einen ausgebauten Datenträger. Sie schützt nicht vor jemandem, der den Roboter unverändert startet oder Root-Rechte hat.

## Abnahme
Neustart ohne Eingabe. Jede Ablehnung aus Nr. 3 hat einen roten Test. Suche nach dem Geheimnis in `data_dir` und Logs ohne Treffer. Store kopieren und mit `PassphraseProvider` und gesichertem Geheimnis öffnen.
