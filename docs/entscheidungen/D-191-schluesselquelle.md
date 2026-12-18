# D-191 — Austauschbare Schlüsselquelle für unbeaufsichtigten Start

**Status:** Angenommen, ergänzt 2026-12-16 (`D-203`) und 2026-12-17 (`D-207`) · Umsetzung `B-300`, `B-301`, `B-302` · **Ergänzt:** `D-173` · **SPEC:** §2.5, §9.1, §10.2 (Gate A-7)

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
2. **Lieferumfang:** `PassphraseProvider`, `CredentialFileProvider`, `CallbackKeyProvider` (Closure `Fn() -> Result<SecretString, ContextraError> + Send + Sync` für OEM-Anbindungen an DPAPI, PKCS#11 oder Keyrings) und **`Tpm2`** via TPM2 Signed PCR Policies (`systemd-pcrlock` / `systemd-creds --tpm2-public-key`, `SPEC §9.1`, `D-203`). `CredentialFileProvider` liest ein Geheimnis von mindestens 32 Zufallsbytes (64 Hex-Zeichen) aus einer Datei, die erst zur Laufzeit existiert.
3. **TOCTOU-feste Fail-closed-Prüfung in `CredentialFileProvider` (ohne `unsafe`):**
   - Existierenden Vorfahren von `data_dir` bestimmen und kanonisieren.
   - Credential-Datei öffnen und **auf dem offenen `File`-Deskriptor** `file.metadata()` prüfen: reguläre Datei (`is_file()`), Rechte für Gruppe oder andere verboten (`mode & 0o077 == 0`), Gerätevergleich (`dev()`) gegen `data_dir`.
   - Kanonischen Pfad der Datei gegen den kanonischen `data_dir`-Pfad prüfen (innerhalb von `data_dir` → `PolicyViolation`).
   - Lesen auf maximal 4 KiB begrenzen (`take(4096)`), genau einen abschließenden Zeilenumbruch (`\r\n` oder `\n`) entfernen, mindestens 32 Zufallsbytes erzwingen.
   - Liegt die Datei auf demselben Gerät wie `data_dir`: `Allow` gestattet, `Warn` (`Edge`) protokolliert eine Warnung, `Reject` (`Regulated`) verweigert mit `PolicyViolation`.
4. **Dreistufige Hierarchie & Geheimniswechsel (`D-203`, `D-207`):** `Wurzel → Epochen-Schlüssel (neu je Widerruf) → Store-DEK / Subject-DEK`. `Contextra::change_passphrase(&self, old: &dyn KeyProvider, new: &dyn KeyProvider) -> Result<(), ContextraError>` verpackt die Schlüsselhierarchie neu; Daten bleiben unberührt.
5. Kein stiller Rückfall auf unverschlüsselt oder auf eine andere Quelle.
6. Der Schlüssel kommt nie aus einer Umgebungsvariablen der Bibliothek, nie ins Log und nie in eine Fehlermeldung.
7. **Notfallzugang & Offline-Recovery-Slot (`SPEC §9.1`, `D-203`):** Gegen TPM2-OTA-Lockout trägt `keys.hdr` zusätzlich einen **Offline-Recovery-Slot** (neben dem Offline-Backup des Geheimnisses für Ersatzhardware). `ctx_emergency_wipe` (`D-190`, `D-204`) vernichtet sämtliche Slots in `keys.hdr` einschließlich des Offline-Recovery-Slots sowie `keys/subjects.kdb`.
8. **Windows:** `PassphraseProvider` und eigene Umsetzungen von `KeyProvider` gehen wie unter Linux, etwa mit einem Geheimnis aus DPAPI. `CredentialFileProvider` meldet `CapabilityUnsupported`, solange Rechte und Gerät dort nicht geprüft werden können. Er überspringt keine Prüfung.

## Grenzen
Die Gerätebindung schützt einen ausgebauten Datenträger. Sie schützt nicht vor jemandem, der den Roboter unverändert startet oder Root-Rechte hat.

## Abnahme
Neustart ohne Eingabe. Jede Ablehnung aus Nr. 3 hat einen roten Test. Suche nach dem Geheimnis in `data_dir` und Logs ohne Treffer. Store kopieren und mit `PassphraseProvider` und gesichertem Geheimnis öffnen.
