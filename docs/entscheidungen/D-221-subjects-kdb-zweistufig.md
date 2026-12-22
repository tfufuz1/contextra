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
- **Füllen der Reihe nach:** Ein neuer Eintrag kommt in die Wurzel, bis deren 512 erreicht sind, dann in das erste Blatt mit Platz, sonst in ein neues. Es gibt keine Umverteilung. Grenze: 509 Blätter, rund 519.000 Einträge; darüber ein typisierter Fehler.
- **Gültiger Platz eines Blatts:** Der Platz, dessen Epoche gleich `created_epoch` seines `LeafKek` in der gültigen Wurzel ist. Der andere ist ungültig und wird beim Öffnen genullt.
- **Änderung in einem Blatt:** (1) neuer Blatt-KEK, Blatt in den ungültigen Platz, `fdatasync`; (2) Rotation der Wurzel nach `D-215`, die den neuen Blatt-KEK enthält und den alten nicht mehr; (3) `keys.hdr`; (4) `MANIFEST`; (5) alten Platz der Wurzel **und** des Blatts nullen. Die Wurzel ist der einzige Umschaltpunkt. Ein Widerruf schreibt damit höchstens ein Blatt und die Wurzel.
- **Speicher:** Beim Öffnen wird je Blatt nacheinander entschlüsselt, ein Verzeichnis (`kind`, `id_hash`, `dek_id`, Blattnummer) ohne Schlüsselmaterial aufgebaut und die Tabelle wieder freigegeben. Gesperrt bleiben die Wurzel und höchstens zwei Blätter.
- **`dek_id`** ist zufällig und wird gegen das Verzeichnis aller Blätter auf Eindeutigkeit geprüft; bei Hunderttausenden Einträgen sind Zufallstreffer in 32 Bit sonst zu erwarten.
- **`emergency_wipe`** vernichtet Wurzel und `keys.hdr` zuerst; ohne Wurzel sind alle Blätter unlesbar. Danach folgen die Blattdateien.

## Umsetzung

`B-300` baut die Wurzel ohne Blätter und begrenzt sie auf 512 Einträge. `B-307` ergänzt die Blätter. Der Store schließt die Registratur erst an, wenn `B-307` steht.

## Grenzen der Zusage

Wie `D-215`: Eine alte Kopie von Wurzel, Blatt und `keys.hdr` samt damaliger Passphrase öffnet den damaligen Stand. Nullen garantiert auf SSD und CoW-Dateisystemen keine Vernichtung (`SPEC §9.2`).

## Abnahme

Tests in `B-307`: 513. Eintrag landet in einem Blatt; Widerruf in einem Blatt lässt alle übrigen Dateien unberührt; Absturz nach jedem der fünf Schritte ergibt genau den alten oder neuen Stand; erzwungene `dek_id`-Kollision; Datei mit unbekanntem Flag wird abgelehnt.
