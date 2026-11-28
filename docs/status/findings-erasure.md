---
title: "Status: Löschkette"
kind: status
status: informativ
---

# Status Löschkette

Normtext: [model.md](../spec/erasure/model.md).

### 5.3 Umsetzungsstand je Crate

| Crate | Stand | Offen |
| --- | --- | --- |

### 5.4 Offene Befunde (verbindlich; Details und Belege in `14` §2)

Schwere: **S1** Löschzusage falsch oder Job hängt (blockiert Auslieferung) · **S2** Härtung · **S3** Hygiene. Tests zu S1-Befunden müssen vor der Korrektur rot sein.

| ID | Sev | Kurzbefund | Korrektur | WP |
| --- | --- | --- | --- | --- |
| FND-ERA-45 | S1 | Treiber ruft `record_layer` vor `purge_store`; `record_layer` verlangt `Purging`, das nur `purge_store` setzt ⇒ `InvalidTransition` | NCH-04 `begin_purge` | E0 |
| FND-ERA-46 | S1 | `fail()` lehnt `Failed→Failed` ab, Treiber verwirft das Ergebnis (`let _ =`); Quarantäneschwelle doppelt (Kernel hart 10, Engine konfigurierbar) | eine Schwelle im Kernel (DEC-040), Ergebnis auswerten | E0 |
| FND-ERA-47 | S1 | Verifikationsreste werden nie nachgearbeitet: Layer-Cursor bleibt `None` | `fail(.., Some(l), ..)` löscht `layer_cursor[l]` (live und Replay) | E0 |
| FND-ERA-48 | S1 | Layer unverdrahtet ⇒ `Sealed` mit leerem Lauf, Garantie wirkt zu hoch (I-6) | `required_layers`, Builder (NCH-06) | E3 |
| FND-ERA-49 | S1 | `on_gate`-Fehler werden nur geloggt | Layer „unmasked“ ⇒ Retry, kein `Verifying`; C8-Ergebnisfilter | E2 |
| FND-ERA-51 | S1 | WAL-Zeuge liest nur aktives WAL, ignoriert Lesefehler, Rohbytesuche versagt bei Verschlüsselung | alle Segmente, Lesefehler ⇒ `ScanFailed`, Technik `Structural` | E4 |
| FND-ERA-54 | S1 | `restore_checkpoint` prüft nur aktive Gates; nach `Completed` stellt ein alter Checkpoint Gelöschtes wieder her | NCH-05 Erasure-Floor, Pflicht-Layer Checkpoint | E5 |
| FND-ERA-57 | S1 | Ein Job monopolisiert den Worker | ein Tick je Job und Pass, `DriveOutcome::Progress`, SLA-Jobs zuerst | E6 |
| FND-ERA-58 | S1 | Startfenster: Layer-Lesepfade vor `mask_layers` unmaskiert | Startreihenfolge §5.6, `NotReady` | E2 |
| FND-ERA-50 | S2 | Encoder in `journal.rs` mit `_ =>`-Fallbacks (falsche Persistierung bei neuen Enum-Werten) | fallibel, G-9 | E6 |
| FND-ERA-52 | S2 | `ErasureId` aus Uhr-gesätem PRNG | NCH-07 (`KeyMaterialSource`) | E6 |
| FND-ERA-53 | S2 | Observer-Zustellung nicht durabel, untracked `tokio::spawn` | `TaskTracker`, Replay `Gated` beim Start | E2 |
| FND-ERA-56 | S2 | `tenant_of` fällt auf `SYSTEM` zurück | leerer Scope ⇒ `InvalidTarget` | E7 |
| FND-ERA-59 | S2 | G-2-/G-3-Baseline wächst (Engine-Löschkette, CRUD) | Verstöße beheben, Baseline schrumpft | E7 |
| FND-ERA-55 | S3 | `reap_expired`-Ergebnis verworfen | erfassen, in `exceptions`/Metrik | E7 |

**Weitere Altbefunde aus `00` §2, am HEAD nicht neu geprüft:** FND-ERA-07/FND-ERA-41 (Rückbau `legacy-erasure`, siehe DEC-039), FND-ERA-10 (Manifest/Recovery auf `StoreIo`, hängt an WP-STO-01), FND-ERA-11 (HNSW `save_internal` verschluckt Fehler, bestätigt durch `persistence/atomic.rs`), FND-ERA-15 (WAL-Schnitt gesperrt bis `TST-STORE-ROT-1` grün), FND-ERA-34 (= NCH-01), FND-ERA-43, FND-ERA-44 (`drop_collection` nicht atomar ⇒ wird `erase(Collection)`), FND-ERA-25 (Legacy-Symbol nur in einem Store-Test).

### 5.5 Nachträge NCH-01 … NCH-08

| ID | Inhalt | HEAD | WP |
| --- | --- | --- | --- |
