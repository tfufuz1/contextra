# D-221 — `keys/subjects.kdb` wächst zweistufig statt über Hash-Shards

**Status:** Angenommen 2026-12-22 · **Ergänzt:** `D-203`, `D-215`, `D-216` · **Ersetzt:** in `docs/SPEC-IMPL-DR1.md` §6.2 die Overflow-Shards (`shard = id_hash_u16 % shard_count`) · **SPEC:** §9.1

## Kontext

Ein Platz fasst 1.021 Einträge zu 64 Byte, also grob so viele Personen, Dokument- und Hold-Schlüssel je Store. Für Kliniken und Kanzleien reicht das nicht. Der Bauplan sah Hash-Shards vor. Das trägt nicht:

1. `shard_count` steht nirgends im Format, und `hash % count` überfüllt einzelne Shards, lange bevor alle voll sind.
2. Alle Shards hingen am selben Epoch-KEK. Jeder Widerruf müsste jeden Shard neu schreiben, und ein Absturz dazwischen ließe Shards verschiedener Epochen zurück.
3. Eine Rotation hält alte und neue Tabelle zugleich im gesperrten Speicher. Bei 512 KiB je Prozess (`MAX_LOCKED_VAULT_BYTES`) endet das bei rund 4.000 Einträgen.

## Verworfen

- **Shards beim Überlauf neu verteilen:** schreibt alle Schlüssel um, mit einem Absturzpunkt je Datei.
- **Größerer Platz:** verschiebt Punkt 3 nur und schreibt bei jedem Widerruf alles neu.

## Festlegung

`keys/subjects.kdb` ist die **Wurzeltabelle**. Weitere Schlüssel liegen in Blattdateien `keys/subjects-{nr:04x}.kdb` im selben Zwei-Platz-Format, jede unter einem eigenen zufälligen Blatt-KEK. Die Blatt-KEKs stehen in der Wurzel.

- **Wurzel:** Store-DEK, Signatur-Seed, höchstens 512 Einträge insgesamt, die keine Blatt-KEKs sind, und bis zu 509 Einträge `kind = 6` (`LeafKek`): `id_hash` = Blattnummer als `u16` LE, Rest null; `key_material` = Blatt-KEK; `created_epoch` = Epoche, in der er entstand; `dek_id` eindeutig wie bei jedem DEK. Mit dem ersten Blatt wird das Flag `HAS_OVERFLOW_SHARDS` (Bit 2) gesetzt; ein Leser, der es nicht kennt, lehnt die Datei ab.
- **Füllen der Reihe nach:** Ein neuer Eintrag kommt in die Wurzel, bis deren 512 erreicht sind, dann in das erste Blatt mit Platz, sonst in ein neues. Es gibt keine Umverteilung. Die Blattnummern sind lückenlos ab 0; ein geleertes Blatt bleibt mit null Einträgen bestehen. Grenze: 509 Blätter, rund 519.000 Einträge; darüber ein typisierter Fehler.
- **Gültiger Platz eines Blatts:** Der Platz, den der `LeafKek` aus der gültigen Wurzel öffnet (Commitment) und dessen Epoche gleich `created_epoch` dieses `LeafKek` ist. Die Epoche allein genügt nicht: Zwei Ergänzungen in derselben Epoche tragen dieselbe. Eindeutig macht den Platz, dass **jede** Änderung eines Blatts einen neuen Blatt-KEK erzeugt. Der andere Platz ist ungültig und wird beim Öffnen genullt, sobald `keys.hdr` und `MANIFEST` dieselbe Epoche tragen.
- **Widerruf in einem Blatt:** (1) neuer Blatt-KEK, Blatt in den ungültigen Platz, `fdatasync`; (2) Rotation der Wurzel nach `D-215`, die den neuen Blatt-KEK enthält und den alten nicht mehr; (3) `keys.hdr`; (4) `MANIFEST`; (5) alten Platz der Wurzel **und** des Blatts nullen. Die Wurzel ist der einzige Umschaltpunkt. Ein Widerruf schreibt damit höchstens ein Blatt und die Wurzel.
- **Neuer Eintrag in einem Blatt:** nur (1), die Wurzel unter **demselben** Epoch-KEK mit höherer Generation, dann (5). Ohne Widerruf muss nichts Altes unlesbar werden, und eine Rotation je Ergänzung verlangte je neuem Subjekt ein `MANIFEST`. Der neue Blatt-KEK sorgt dafür, dass eine alte Kopie der Wurzel spätere Einträge nicht öffnet.
- **Neues Blatt:** Die Datei entsteht mit `write_atomic_private`, bevor die Wurzel sie nennt. Nach einem Absturz dazwischen bleibt eine Datei ohne `LeafKek` liegen; niemand kann sie öffnen, das nächste neue Blatt ersetzt sie.
- **Öffnen nach einem Schreibfehler:** Ein gelesener Stand kann nach gescheitertem `fsync` allein im Seitencache stehen. Ist der zweite Platz der Wurzel nicht null, schreibt das Öffnen den gültigen zuerst neu und dauerhaft, dann erst nullt es den anderen. Eilt `keys.hdr` dem `MANIFEST` voraus, wird es vor dem Verankern neu geschrieben.
- **Speicher:** Beim Öffnen wird je Blatt nacheinander entschlüsselt, ein Verzeichnis aller Einträge (`kind`, `id_hash`, `dek_id`, Blattnummer) ohne Schlüsselmaterial aufgebaut und die Tabelle wieder freigegeben. Gesperrt bleibt die Wurzel; höchstens zwei Blatttabellen kommen für die Dauer eines Zugriffs hinzu. Abgeleitete `RecordCipher` liegen außerhalb des Tresors und sind auf 1.024 begrenzt. Eine verdrängte entsteht wie nach einem Neustart mit neuer zufälliger Nonce-Basis; die Grenze von 2^30 Nachrichten gilt je Instanz.
- **`dek_id`** ist zufällig und wird gegen das Verzeichnis aller Dateien auf Eindeutigkeit geprüft; bei Hunderttausenden Einträgen sind Zufallstreffer in 32 Bit sonst zu erwarten. Doppelte `dek_id` oder doppelte Namen auf dem Medium sind `IntegrityViolation`.
- **`emergency_wipe`** vernichtet `keys.hdr` und Wurzel zuerst; ohne Wurzel sind alle Blätter unlesbar. Danach folgen Blatt- und Temp-Dateien nach Verzeichnisinhalt. Der Vorgang braucht keine Schlüssel und ist wiederholbar, sonst ließe er sich nach einem Absturz hinter `keys.hdr` nicht beenden.

## Umsetzung

`B-300` baut die Wurzel ohne Blätter und begrenzt sie auf 512 Einträge. `B-307` ergänzt die Blätter. Der Store schließt die Registratur erst an, wenn `B-307` steht.

## Grenzen der Zusage

Wie `D-215`: Eine alte Kopie von Wurzel, Blatt und `keys.hdr` samt damaliger Passphrase öffnet den damaligen Stand. Nullen garantiert auf SSD und CoW-Dateisystemen keine Vernichtung (`SPEC §9.2`).

Wer Dateien zurückspielen kann, kann innerhalb **einer** Epoche einen älteren Stand von Wurzel und Blättern einsetzen: Später ergänzte Schlüssel fehlen dann, widerrufene kehren nicht zurück, denn jeder Widerruf wechselt die Epoche. Das `MANIFEST` kennt nur die Epoche.

## Abnahme

Tests in `B-307`: 513. Eintrag landet in einem Blatt; Widerruf in einem Blatt lässt alle übrigen Dateien unberührt; Absturz nach jedem der fünf Schritte ergibt genau den alten oder neuen Stand; erzwungene `dek_id`-Kollision; Datei mit unbekanntem Flag wird abgelehnt. Dazu: Absturz beim Ergänzen und beim Anlegen eines Blatts, zurückgespieltes Blatt, geleertes Blatt, fortgesetzte Vernichtung, gescheiterter `fsync` vor dem Öffnen.
