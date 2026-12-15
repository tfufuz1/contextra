# D-191 — Austauschbare Schlüsselquelle für unbeaufsichtigten Start

**Status:** Angenommen, Umsetzung `B-49` · **Ergänzt:** `D-173` · **SPEC:** §8.6

## Kontext
Ein verschlüsselter Store öffnet nur mit Passphrase (`with_encryption_passphrase`, `KeyManager::unlock`). Nach einem Stromausfall müsste ein Mensch sie eingeben oder sie läge im Klartext im Startskript.

## Optionen
- **A: TPM-, OP-TEE- und Keystore-Anbindung im Kern.** Verworfen für 1.0: C-Abhängigkeiten, je Plattform anders, ohne Zielgerät nicht prüfbar.
- **B: Neuer Schlüsseltyp in `keys.hdr`.** Verworfen: Formatänderung ohne Gewinn.
- **C: Schmaler Port, der ein Geheimnis liefert. Die Hardware-Bindung übernimmt das Betriebssystem.** Gewählt.

## Entscheidung
1. Trait `KeyProvider` in `contextra-crypto` mit einer Methode, die ein `SecretString` liefert. Es durchläuft unverändert Argon2id und `keys.hdr`, das Format bleibt gleich.
2. Lieferumfang: `PassphraseProvider` und `CredentialFileProvider`. Letzterer liest ein Geheimnis von mindestens 32 Zufallsbytes (hex) aus einer Datei, die erst zur Laufzeit existiert. Empfohlener Weg unter Linux ist ein per `systemd-creds` verschlüsseltes Credential mit TPM2-Bindung.
3. Fail-closed: Abgelehnt werden Dateien innerhalb des `data_dir`, Dateien mit Rechten für Gruppe oder andere und zu kurze Geheimnisse. Liegt die Datei auf demselben Gerät wie das `data_dir`, warnt `Edge` und verweigert `Regulated`.
4. Ein Wechsel des Geheimnisses nutzt das vorhandene `KeyManager::change_passphrase`. Es verpackt nur den DEK neu, die Daten bleiben unberührt. An der Fassade fehlt dafür ein Aufruf.
5. Kein stiller Rückfall auf unverschlüsselt oder auf eine andere Quelle.
6. Der Schlüssel kommt nie aus einer Umgebungsvariablen der Bibliothek, nie ins Log und nie in eine Fehlermeldung.
7. Ohne Wiederherstellungsgeheimnis ist ein Store nach Verlust des TPM verloren. Die Betriebsdoku verlangt ein zweites, getrennt verwahrtes Geheimnis. Dafür braucht `keys.hdr` einen zweiten Umschlag (**Soll**, formatrelevant, nur zusammen mit `B-22`).

## Grenzen
Die Gerätebindung schützt einen ausgebauten Datenträger. Sie schützt nicht vor jemandem, der den Roboter unverändert startet oder Root-Rechte hat.

## Abnahme
Neustart ohne Eingabe. Jede Ablehnung aus Nr. 3 hat einen roten Test. Suche nach dem Geheimnis in `data_dir` und Logs ohne Treffer.
