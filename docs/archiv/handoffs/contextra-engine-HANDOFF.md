# Handoff `contextra-engine` (Stand 12.12.2026)

Für den Nachfolger in einer neuen Sitzung. Maßgeblich bleiben `CLAUDE.md`, SPEC, Register und `PLAN.md` (§10 Schritte, §15 Protokoll). Auftrag: `contextra-engine` produktionsreif machen (Lückenanalyse `EX-01`…`EX-25` in `docs/fehlerinventar.md`). Er ist **nicht** abgeschlossen.

## 1. Erledigt und gepusht

| Befund | Commit | Inhalt | Tests (`tests/erase.rs`, vorher rot) |
| --- | --- | --- | --- |
| `EX-01` | `5152ea908` | `erase(Slots)` kürzt die Manifeste im selben Commit | `erase_slots_then_delete_and_upsert_succeed`, `erase_all_slots_leaves_deletable_doc` |
| `EX-03` | `859df85c5` | Löschsperre je `(tenant, col, gen)` | `gate_survives_cutover` |
| `EX-05` | `26407aee4` | Manifest trägt die Version des Stores (auch nach Cutover) | `recreated_doc_stays_writable`, `doc_stays_writable_after_cutover` |

Verhaltensänderung: Die Compaction erhöht die Dokumentversion; `ExpectedVersion::Exactly` mit älterem Stand liefert `Conflict`. Datenstände, die schon abweichen, werden nicht repariert.

## 2. Entscheidung, die beim Nutzer liegt (vor E2)

`EX-02`: Nach `delete` fehlt das Manifest, `erase` kann die Slots nicht mehr auflösen. Format auf der Platte, **nicht ohne Antwort umsetzen**.

- **Tombstone-Manifest (Empfehlung):** `delete` hinterlässt `doc_key`, Slot-Liste, Generation, Version. Eine Quelle der Wahrheit.
- **Sekundärindex `doc_key → Slots`:** Manifest bleibt, zweiter Bestand muss konsistent bleiben.

Die Frage wurde am 12.12.2026 gestellt und ist offen. Weitere Rückfragen stehen vor E6 (Quarantäne beim Replay), E8 (Neu-Einbettung), E10 (Schlüsselformat Ersetzungs-Links), E16 (Text-Segmentformat), E18 (Packer), bei neuen `MAX_*`-Konstanten und bei Änderungen an `capabilities.toml`.

## 3. Offen, in dieser Reihenfolge

1. Rote Tests zu `EX-04` (a/b/c), `EX-23`, `EX-25`.
2. E2 (nach Antwort), E4, dann E6, E7, E9; E8 und E10 nach Rückfrage.
3. E11…E21: Filter/`as_of`/Export/ACL, Provenienz, Compaction-Auslöser (vorher `EX-25`), inkrementelle Sichtbarkeit, Speicher, HNSW/Text-Segmente, Metriken, API ≤ 150, Ratschen-Tests (30 Dateien, Klasse K zuerst), Loom, Doku.

## 4. Geprüft und nicht geprüft

Engine-Tests grün auf dem isolierten Stand von `26407aee4`; Store-Tests grün im Arbeitsbaum mit fremden, uncommitteten Änderungen. **Nicht geprüft:** Loom, `cargo deny`, Workspace-`clippy` und Arch-Tests nach `EX-05` (davor schlug `d94_from_wire_allowlist_gilt` in der fremden `store/src/limits.rs` fehl).

## 5. Fallen

- Eine zweite Sitzung arbeitet im selben Arbeitsbaum (`store`, `vector`, `text`). Nur eigene Hunks committen (separater Index über `GIT_INDEX_FILE`), nichts zurücksetzen.
- `/tmp` ist ein kleines tmpfs; Store-Tests mit `TMPDIR` unter `target/` laufen lassen, sonst „No space left on device“.
- `cargo test -p contextra-store` braucht mehr als 10 Minuten, also im Hintergrund starten.
- `VisTable`: `NEVER = u64::MAX`; `CommitSeq::from_wire` ist nur in `vis_table.rs`, WAL und Manifest erlaubt (`D-94`).
