# Contextra – Entscheidungsregister Rev. 18 (synchronisiert mit SPEC v7.3)

Eine Datei je Entscheidung unter `docs/entscheidungen/`. Kennung suchen: `tools/cc/lookup.sh D-186`.

| Kennung | Entscheidung |
| --- | --- |
| [`D-180`](entscheidungen/D-180-physical-ai.md) | Physical AI als Einsatzprofil |
| [`D-181`](entscheidungen/D-181-entscheidungsregister.md) | Entscheidungsregister als Einzeldokumente |
| [`D-182`](entscheidungen/D-182-publikationsprotokoll.md) | Publikation und Aufräumen von Segmentdateien |
| [`D-183`](entscheidungen/D-183-stromausfall-gate.md) | Stromausfall-Gate mit Verlustprüfung |
| [`D-184`](entscheidungen/D-184-kaltstart-und-speicher.md) | Kaltstart und Speicherspitze: messen, dann Rebuild entfernen |
| [`D-185`](entscheidungen/D-185-deterministisches-hashing.md) | Deterministisches Hashing |
| [`D-186`](entscheidungen/D-186-frist-und-anytime.md) | Frist und Anytime-Antwort an Lese-APIs |
| [`D-187`](entscheidungen/D-187-beobachtungs-warteschlange.md) | Nicht blockierende Beobachtungs-Warteschlange |
| [`D-188`](entscheidungen/D-188-herkunft-zeit-vertrauen.md) | Herkunft, Roboterzeit und Vertrauen ohne neuen Formatbruch |
| [`D-189`](entscheidungen/D-189-schutz-vor-automatischer-loeschung.md) | `RetentionPin` und eindeutige Pin-Begriffe |
| [`D-190`](entscheidungen/D-190-c-abi.md) | C-ABI als dritte Unsafe-Insel |
| [`D-191`](entscheidungen/D-191-schluesselquelle.md) | Austauschbare Schlüsselquelle für unbeaufsichtigten Start |
| [`D-192`](entscheidungen/D-192-einsatzprofile.md) | Einsatzprofile, Platzreserve und Threads |
| [`D-193`](entscheidungen/D-193-loeschung-und-sicherungen.md) | Löschgarantie und Sicherungen |
| [`D-194`](entscheidungen/D-194-backlog-je-crate.md) | Backlog je Crate |
| [`D-195`](entscheidungen/D-195-freigabe-in-zwei-stufen.md) | Freigabe in zwei Stufen: 1.0 Kern, 1.1 Robotik-Profil |
| [`D-196`](entscheidungen/D-196-sstable-lesepfad.md) | `mmap` im SSTable-Lesepfad |
| [`D-197`](entscheidungen/D-197-loeschen-nebenlaeufig-und-vollstaendig.md) | Löschen: nebenläufig sicher und vollständig ohne Vollscan |
| [`D-198`](entscheidungen/D-198-suche-nicht-auf-dem-executor.md) | Suche rechnet nicht auf dem Tokio-Executor |
| [`D-199`](entscheidungen/D-199-lebenszyklus-und-herunterfahren.md) | Lebenszyklus, geordnetes Herunterfahren und Fassaden-Schnitt |
| [`D-205`](entscheidungen/D-205-relationen-in-der-engine.md) | Relationen, Ableitungskaskade und Pfadsuche in der Engine |

Ältere Kennungen (`D-01`…`D-179`, `E-xx`, `W-xx`, `PA-xx`): [`00-historische-kennungen.md`](entscheidungen/00-historische-kennungen.md). Ihre Herleitungstexte sind entfernt, der verbindliche Wortlaut steht in der SPEC.

**Regeln (`D-181`):**
- Kennungen werden nie wiederverwendet. Die nächste freie ist D-206.
- Jede Datei beschreibt den geltenden Stand und wird bei Änderungen umgeschrieben. Eine neue Kennung gibt es nur für ein neues Thema.
- Wer an Contextra arbeitet, entscheidet selbst, wenn es dem Produkt hilft. SPEC, Entscheidung, Code und Backlog ändern sich im selben Commit.
- Bei Widerspruch gilt die SPEC, danach die neuere Entscheidung.
- Jede Entscheidung nennt Kontext, Optionen oder Begründung, Festlegung und Abnahme. Umsetzungsschritte stehen im Backlog des jeweiligen Crates (`D-194`).
