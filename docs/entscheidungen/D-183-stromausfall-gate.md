# D-183 — Stromausfall-Gate mit Verlustprüfung

**Status:** Angenommen, revidiert 2026-12-17 (`D-207`) und 2026-12-23 (Nr. 8 bis 10, `B-551`). Für den alten Kern umgesetzt, für den neuen offen (`B-528`) · **SPEC:** §4 R-11, §5.5

## Kontext
Das frühere Orakel in `crates/contextra-store/tests/core/crash_prefix_enumeration.rs` prüfte nur die *vorhandenen* Commits. Eine Recovery, die nach jedem Schnitt alles verwirft, hätte bestanden, ebenso ein Store, der sich nicht mehr öffnen lässt.

Mit dem neuen Orakel fiel sofort ein Fehler auf: Ein mitten im 24-Byte-Header abgerissenes letztes WAL-Segment ließ den Store nicht mehr öffnen (`MFW5 WAL header truncated`). Das ist real möglich, weil Header und erste Frames gemeinsam in eine mit Nullen vorgefüllte Datei geschrieben werden.

## Entscheidung
1. Das Orakel kennt zu jedem Commit das Frame-Ende. Bricht das Schreiben bei `off` ab, sind **genau** die Commits mit Frame-Ende ≤ `off` sichtbar.
2. Geprüft werden beide Bruchformen: gekürzte Datei und ab `off` genullte Datei (Vorabfüllung). In beiden muss der Store unter **jeder** `WalTailPolicy` öffnen.
3. Ein gekipptes Byte darf nie still Commits kosten. Commits vor der Schadstelle sind sichtbar und fehlende werden im `OpenReport` gemeldet, oder das Öffnen wird abgelehnt.
4. Ein abgerissener Header mit ausschließlich Nullen dahinter gilt als unbegonnenes Segment: Es kann keinen bestätigten Commit enthalten, wird entfernt und in `wal_torn_tail_total` gezählt. Das gilt nur für das letzte Segment und nur für einen Anfang von `MFW5`. Fremde oder ältere Formate bleiben fail-closed.
5. Die Vollmatrix umfasst jeden Byte-Offset des **beschriebenen** Bereichs, dazu Stichproben in der Vorabfüllung. Alle Offsets der 1-MiB-Datei wären rund eine Million Öffnungen je Variante ohne zusätzliche Aussage.
6. CI fährt `p6_ci_*` (Header, Frame-Grenzen, je Frame Sync, Länge und Nutzdaten), die Release-Pipeline `p6_full_*`. Ohne grüne Vollmatrix gibt es kein Release.
7. Rot-Probe (R-12): `p6_orakel_erkennt_verstoesse` belegt, dass verlorene, erfundene, halbe und still verworfene Commits erkannt werden.
8. **Bestätigte Grenze im Frame (`MFW5` Version 2, `B-551`).** Jeder Frame nennt das Ende des letzten Frames, den ein `fsync` vor seinem Schreibvorgang bestätigt hat. Grund: Ein Gruppencommit ist ein `write` und ein `fsync`. Bei Stromausfall dazwischen überlebt eine beliebige Teilmenge der Sektoren, und ein gültiger Frame hinter einem abgerissenen sah bisher aus wie Schaden an bestätigten Daten. Nennt ein späterer Frame-Kopf eine Grenze hinter der Schadstelle, scheitert das Öffnen mit `WalCorruption`. Sonst liegt der Schaden in der letzten Gruppe: Steht dort nur der Anfang eines Frames, wird gekürzt und gezählt, alles Übrige folgt der `WalTailPolicy`. Version 1 wird abgelehnt, bevor sich etwas ändert.
9. **Abgelöste Segmente sind bestätigt (`B-587`).** Der Writer beginnt ein Segment erst nach dem `fsync` des vorigen. Schaden in einem früheren Segment und eine Lücke zwischen zwei Segmenten sind deshalb immer `WalCorruption`. Ein leeres abgelöstes Segment bleibt zulässig.
10. **Verlorener Header-Sektor (`B-52`).** Ist im letzten Segment der Header genullt und dahinter kein Frame-Kopf mehr nachweisbar, gilt die `WalTailPolicy`: Das Segment kommt vollständig in die Quarantäne und steht im `OpenReport`, oder das Öffnen scheitert. Findet sich noch ein Frame, bleibt es beim Ablehnen.

## Geltung für den neuen Kern (`D-207`, Soll)
- Nr. 1, 3, 5, 6 und 7 gelten unverändert für `log-<id>.cseg`.
- Nr. 2 vereinfacht sich: Es gibt keine `WalTailPolicy` mehr, sondern eine feste Regel. Nennt ein späterer Frame eine `durable_seq` ab der gesuchten `CommitSeq`, sind bestätigte Daten beschädigt und das Öffnen scheitert. Sonst ist es ein unbestätigter Abriss.
- Nr. 4 entfällt: Vorbelegte Segmente starten ohne Kopf (erste zwei 4-KiB-Seiten komplett `0x00`); der Segmentkopf wird erst bei Aktivierung geschrieben und gesichert. Nur komplett genullte Seiten 0–1 ohne Folgesegment gelten als nicht aktiviert; ein non-zero-Kopf mit ungültigem Digest scheitert hart mit `LogCorruption` (`D-207 §3.7.4`, `SPEC §5.5`).
- Neu hinzu kommen: Superblock-Plätze, Sektor-Teilmengen einer Gruppe (Umordnung), `EXP-5` (`p6_ingest_create_collection_prefix_matrix` für atomares `CreateCollection`+`BindFingerprint`, `B-55`), LazyFS mit mindestens 3.500 Bestätigungen und `dm-log-writes`. Vor der Feldfreigabe folgen 1.000 harte Stromtrennungen auf R0 und R2.

## Stand des alten Kerns (2026-12-17/18, `D-208`)
- Vollmatrix grün (**Verifiziert**): alle fünf Varianten (`single_op`, `batch`, `group_commit`, `segment_rollover`, `aead`), dazu `11.244` echte `fsync`/`fdatasync`-Syscalls via `strace` und `50× SIGKILL` (`4.788` quittierte Writes, 0 Verluste).
- CI-Stichprobe in allen fünf Varianten grün (**Verifiziert**), vor der Korrektur in allen fünf rot.

## Grenzen
- **Schaden an der letzten bestätigten Gruppe ist nicht von einem abgerissenen Schreibvorgang zu unterscheiden.** Ohne Folgeframe bezeugt nichts im Segment, dass der `fsync` gelang. Das trifft auch einen einzelnen bestätigten Frame. Mit `Quarantine` öffnet der Store dann ohne ihn, gemeldet in `wal_tail_loss` oder, wenn sein Ende fehlt, nur in `wal_torn_tail_total`. Steht statt der ganzen Gruppe nur noch Null, fällt der Verlust gar nicht auf. Abhilfe schafft nur ein Zeuge außerhalb des Segments: Das `MANIFEST` v3 trägt die beim letzten Flush bestätigte Grenze (`B-585` Schritt 6), Commits danach bleiben ungedeckt.
- Geht der Sektor mit dem Header verloren und steht dahinter noch ein Frame, verweigert der Store das Öffnen, auch wenn kein Commit bestätigt war (`B-52`). Das ist fail-closed, aber kein selbsttätiger Wiederanlauf.
- Im Modus `Buffered` ist im letzten Segment nur bestätigt, was das vorige Öffnen dauerhaft neu geschrieben hat. Schaden dahinter folgt der `WalTailPolicy`, auch mitten im Segment.
- Geräte, die `fsync` falsch bestätigen, bildet das Gate nicht ab. Umgeordnete Sektoren sind nur im Modell geprüft (`CrashVfs`, 512-Byte-Sektoren). Das deckt nur ein Test mit echter Stromtrennung auf Zielhardware ab (**Ungeprüft**).
