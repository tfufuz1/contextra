---
title: "Prüfaufträge mit festgelegten Folgen"
kind: reference
status: normativ
source: MSA v2.0 Anhang C; Entscheidungsregister §2; Store-Spez. §7
---

## Anhang C – Prüfaufträge mit festgelegten Folgen

Vollständige Ergebnisse mit Belegen: [Entscheidungsregister](../decisions/README.md). Hier nur Status.

**Beantwortet:** FND-STO-01 Test existiert · FND-STO-02 Loom-Modell mit Rollover vorhanden (prüft nur Modell, FND-STO-18) · FND-STO-04 Poison ab `rename` ⇒ FND-STO-04 erledigt · FND-STO-05 Torn-Tail-Kürzung ⇒ FND-STO-05 erledigt · FND-STO-06 Kurzdatei-Behandlung ⇒ FND-STO-06 erledigt · FND-STO-09 `append_batch` vor `sstables.write()` ⇒ FND-STO-09 erledigt · WP-STO-01 Port ausreichend · FND-STO-03 ⇒ **WP-STO-01 offen** (Zeilen in §6.2 FND-STO-03) · FND-ERA-01 ⇒ FND-ERA-01 · FND-ERA-13 ⇒ FND-ERA-13 · DEC-011 ⇒ DEC-011 (DEC-011) · FND-ERA-38 ⇒ FND-ERA-38 · DEC-020 Intents verarbeitet · FND-ENG-04 Indiz B (Pfade nachziehen) · DEC-018 Feld bleibt (DEC-018) · DEC-019 Migration nach `ResolvedScope` (DEC-019) · WP-VEC-02 ⇒ **V2** · DEC-017 Regel präzisiert (DEC-017) · **FND-QUA-01 Lauf: 1 Verstoß, Baseline `dek.rs` veraltet ⇒ Eintrag streichen (DEC-036)**.

**Ausführung nötig (Konsequenz bereits festgelegt):**

| ID | Prüfauftrag | Grün | Rot |
| --- | --- | --- | --- |
| CHK-01 | `cargo test -p contextra-store --features encryption-at-rest,legacy-wal-key --lib -- wal::tests::io_tests::test_wal_rotate_and_seal_readonly_guarantee` als Nicht-Root | Root-Effekt, kein Fix | Seal erzwingt keine Schreibsperre, Fix in S1 |
| CHK-02 | `cargo build/test/clippy/deny` und die drei `#[ignore]`-Tests | Baseline bestätigt | Befunde in Anhang A, Ignore mit Verweis |
| CHK-03 | `TST-STORE-SST-3`, `TST-VEC-CB-1`, `TST-MCP-CUR-1`, `TST-STORE-LOCK-1` | Matrix-Zeile schließen | WP in §9 ergänzen |
| FND-STO-01 (Lauf) | `manifest_rollover_keeps_wal_hwm_and_dead_sstables` | FND-STO-01 endgültig erledigt | S2 vorziehen |


## 2. Prüfaufträge (PA) – Ergebnisse

Legende: Code (gelesen) · Lauf (ausgeführt) · ▷ Lauf nötig (Konsequenz ist festgelegt).

| ID | Ergebnis | Klasse | Folge |
| --- | --- | --- | --- |
| CHK-01 | Seal-Test unter Root nicht ausführbar | ▷ | grün als Nicht-Root ⇒ kein Fix; rot ⇒ Fix in S1 (unverändert) |
| CHK-02 | Build/Test/Clippy/Deny + 3 `#[ignore]` | ▷ | Baseline nicht bestätigt |
| CHK-03 | `TST-STORE-SST-3`, `TST-VEC-CB-1`, `TST-MCP-CUR-1`, `TST-STORE-LOCK-1` | ▷ | rot ⇒ WP in §9 ergänzen |

---


- **Verifikationsgrenze.** Kompilierbarkeit und Testlauf sind weiterhin **nicht** verifiziert (Sandbox ohne Toolchain). Die Befunde sind Leseergebnisse am Klon; `tools/erasure_gates.py` wurde ausgeführt (FND-QUA-01).
- **Plattform.** Windows ist **Tier 2** (DEC-010): `DirSyncUnavailable` (im Code noch nicht vorhanden), *Regulated* verweigert den Start. Netzwerk-/Overlay-Dateisysteme: keine fsync-Zusage; das Messmedium wird protokolliert (DEC-003).
- **Ungelesene Module.** `sstable/reader.rs`, `block_cache.rs`, `memtable.rs`, `tenant_codec.rs`, `wal/replay.rs`, `erasure/{gate,ledger,journal}.rs` werden im Paket **WP-STO-16 (Codereview)** mit je einer Checkliste geprüft (Bounds und Bloom-FPR, Cache-Poisoning, Eviction unter Last, Shard-Verteilung/Speicherzählung, Präfix-Isolation, HMAC-Kettenrandfälle). Abnahme: je Modul ein Befundbericht, Befunde mit Test.
- **Ressourcenfehler (DEC-021).** `RESERVE`-Datei (8 MiB) für Seal/Rollover bei `ENOSPC`, danach Degraded (read-only), kein Poison; FD-Erschöpfung ⇒ Fehler **vor** `rename`.
- **Zeit/Zufall (DEC-022).** Quarantäne-Zeitstempel über den `Clock`-Port.
- **Sichtbarkeitsmodell (DEC-007).** Sequenznummer ist das Sichtbarkeitskriterium, `TxId` nur Konfliktdomäne; Blockade von WP-STO-11 aufgehoben.
- **Flusher-Hops (DEC-008).** WP-STO-01 führt Write und Sync in **einem** `spawn_blocking` je Batch aus; Verschlüsselungspfad erst nach WP-STO-09 bewerten.
- **`wal_bench` (DEC-008).** Bestätigt: `Wal::open_with_config` und `TempDir` liegen in der Messschleife ⇒ Umbau auf `iter_custom`, bis dahin keine absoluten Latenzen zitieren.
- **Medium (DEC-003).** Gilt für alle Store-Durability-Zahlen (auch `journal_append` in `durable-fs`).
- **Rückschreiben.** K1–K6 aus Teil 2 §1.1 sind in `BENCHMARK_EVIDENCE_ANALYSE` und `IMPLEMENTIERUNGSPLAN` eingearbeitet (Löschsemantik DEC-001, Miri-Scope DEC-005).


- **Sichtbarkeitsmodell – geklärt (DEC-007).** Lesen nutzt `last_applied_seq`; `last_committed_tx` ist Konfliktdomäne, `get_tx_snapshot` und Purge-Snapshot nutzen ihn. Entscheidung: **Sequenznummer ist das Sichtbarkeitskriterium.** Die Blockade von WP-STO-11 ist aufgehoben (Terminierung bleibt Phase 3); Pflichttest: Purge- und Lese-Snapshot sehen dieselbe Schlüsselmenge.
- **`spawn_blocking`-Hops im Flusher – entschieden (DEC-008).** WP-STO-01 (`AppendFile`) führt Write und Sync in **einem** blockierenden Block je Batch aus; Kosten in WP-STO-09 (`flusher_write`, `flusher_fsync`) messen.
- **Verschlüsselter Append-Pfad (DEC-008).** Anteil an `prepare`/`wal_ack` messen, vorher keine Änderung.
- **`wal_bench` – bestätigt (DEC-008).** `Wal::open_with_config` und `TempDir::new()` liegen in der Messschleife; Umbau auf `iter_custom`.
- **Medium (R2) – entschieden (DEC-003).** Zwei Messklassen **M-PLP** und **M-CONSUMER**, getrennt berichtet; gilt auch für `journal_append` in `contextra-durable-fs`.
- **Nicht gelesene Module** → WP-STO-16 (Codereview) mit Checkliste je Modul, siehe Store-Spec Teil 1 §7.
- **Rückschreiben – erledigt.** K1–K6 sind in `BENCHMARK_EVIDENCE_ANALYSE` und `IMPLEMENTIERUNGSPLAN` zurückgeschrieben (K5 ⇒ DEC-001; Plan §12.1 war veraltet).
- **Leerlauf-Timer (DEC-004).** Leader und Flusher warten nicht ohne Mitbewerber; beide Fenster getrennt messen (K2).
