# Historische Kennungen (`D-01`…`D-179`, `E-xx`, `W-xx`, `PA-xx`)

Die Herleitungstexte der Rev. 1–15 wurden aus dem Arbeitsbaum entfernt und werden nicht wiederhergestellt (`D-181`). Die Kennungen bleiben **vergeben** und werden nie neu belegt. Verbindlich ist allein der Wortlaut an der genannten Fundstelle. Code-Kommentare mit weiteren Altkennungen bleiben gültige Herkunftshinweise ohne eigene Normkraft.

Die Tabelle führt nur Kennungen, die ein aktives Dokument zitiert. Die Kurzfassung gibt den Inhalt der Fundstelle wieder, nicht den gelöschten Originaltext.

| Kennung | Wirksamer Inhalt (Kurzfassung) | Fundstelle |
| --- | --- | --- |
| `D-01` | `delete` ist Retire, nicht physische Entfernung | SPEC §5.2 |
| `D-34` | Stufen der physischen Löschung (`erase`) | SPEC §5.2 |
| `D-56` | Fehlerpfade bei I/O-Fehlern | SPEC §4 R-10 |
| `D-61` | Nicht-Ziele der Version 1.0 | SPEC §2 |
| `D-66` | Commit- und Sichtbarkeitsmodell (Beginn des Blocks `D-66`…`D-70`) | SPEC §5.1 |
| `D-70` | Commit- und Sichtbarkeitsmodell (Ende des Blocks) | SPEC §5.1 |
| `D-83` | Schutz vor Wiederverwendung eines `doc_key` (ABA). Im neuen Kern über die globale `CommitSeq` | `D-207` Abschnitt 0.4, BACKLOG `contextra-store` |
| `D-84` | Einziger Durable-Write-Pfad | SPEC §4 R-4 |
| `D-85` | Zero-Panic-Gate | SPEC §4 R-1 |
| `D-93` | Kein stilles Verwerfen von Fehlern | SPEC §4 R-1 |
| `D-94` | Kein `u64::MAX` als Sequenz-Sentinel, `CommitSeq::from_wire` nur in Dekodierern | `tests/arch`, BACKLOG `contextra-store` |
| `D-95` | Schwelle für die Collection-Verdichtung | BACKLOG `B-37` |
| `D-98` | Platzreserve `RESERVE` | SPEC §4 R-10, BACKLOG |
| `D-101` | Garantiegrenze und Sprachgate für Löschaussagen | SPEC §5.2 |
| `D-109` | Sync-Regeln, kein `sync_all` außerhalb der Naht | SPEC §4 R-4 |
| `D-110` | Fehlerdesign, `ContextraError` ≤ 24 Byte | SPEC §4 R-6 |
| `D-112` | Lock-Rangordnung des Stores. Im neuen Kern Rang als Typparameter | SPEC §4 R-5, `D-207` |
| `D-119` | Generierte Berichte nur nach `target/reports/` oder ins git-ignorierte `docs/kontext/` | SPEC §1 |
| `D-153` | Produktauftrag und Qualitätsgates | SPEC §2, §7 |
| `D-156` | Suchverhalten (Block Suche und Ingest) | SPEC §6.1 |
| `D-157` | Suchverhalten (Block Suche und Ingest) | SPEC §6.1 |
| `D-158` | Löschung nach Quelle mit Nachweis | SPEC §9.2 |
| `D-159` | Suchverhalten (Block Suche und Ingest) | SPEC §6.1 |
| `D-169` | Abbau ignorierter Tests | BACKLOG `B-16` |
| `D-171` | Produktauftrag und Lieferform 1.0 | SPEC §2 |
| `D-172` | Lizenzmodell | SPEC §2 |
| `D-173` | Ein DEK je Store, Mandantentrennung je Verzeichnis | SPEC §5.1 |
| `D-174` | Lesepfad `pread` mit Block-Cache | SPEC §5.7, `D-196` |
| `D-175` | `STORE_FORMAT = 8`, Migrationspflicht ab 1.0. Vor 1.0 folgt Format 9 | SPEC §5.1, `D-207` |
| `D-176` | `ReadOnlyDegraded` bei WAL-ENOSPC mit Reserve | SPEC §4 R-10 |
| `D-177` | Rahmung nicht vertrauenswürdiger Treffer | SPEC §6.1 |
| `D-178` | Bereinigung doppelter Typen und toter Ports | SPEC §3.2 |
| `D-179` | 3-Schichten-Dokumentation, Plattformen | SPEC §1, §7 |
| `E-57` | Regeln für Schlüsseltypen | SPEC §4 R-2 |
