# D-225 — Eigenbau bleibt nur bei mindestens gleichwertiger Löschung; freigegebene Entfernungen

**Status:** Angenommen 2026-12-24 (Weisung des Besitzers) · **Ergänzt:** `D-207`, `D-211`, `D-223`, `D-224` · **SPEC:** §9.2.1

## Kontext

Die Prüfung der Ersetzbarkeit (Stand `11e42c202`) hat Kandidaten zum Ersetzen und Löschen gesammelt. Ihre Belege sind teils alt, teils fehlen sie. Es braucht ein Maß und eine klare Liste dessen, was umgesetzt werden darf.

## Kriterium

Eine Komponente, auch der eigene Speicherkern, bleibt nur, wenn sie saubere DSGVO-Löschung (`SPEC §9.2.1`, `L-1` bis `L-9`) mindestens so gut leistet wie eine etablierte Lösung. „Besser“ oder „schlechter“ gilt nur gemessen. Solange nichts belegt ist, bleibt der Bestand.

**Zum Ersetzen durch eine Fremdlösung ist derzeit nichts freigegeben.** Keine neue Abhängigkeit, kein neues Dateiformat und kein Adapter entsteht aus dieser Entscheidung.

## Freigegeben (nur Entfernen oder Vereinfachen)

### F-1: `CSG2`/`ACT7` zu Ende entfernen

Schon beschlossen (`D-211`, `D-223`). Zuständig: `contextra-store` (`B-537`, `B-557`), die Umsetzung liegt beim Store-Agenten.

- **Entfällt:** Segmentschreiber und -leser `src/csg2.rs`, `src/lsm/ops/segment_merge.rs`, `src/lsm/ops/segment_restore.rs`, `src/erasure/purge_segments.rs`, `src/segments.rs`; der `ACT7`-Katalogsnapshot und die nur dafür dienenden Teile von `src/lsm/catalog_state.rs`; die `CSG2`-Zweige in `lsm/recovery.rs`, `lsm/health.rs`, `lsm/ops/compaction.rs`, `manifest/artifacts.rs`, `erasure/quarantine.rs`, `file_ledger.rs`; das Messfeature für „ohne `CSG2`“ in `Cargo.toml` (`B-1060`); das Fuzz-Ziel `fuzz_csg2_decode`; Tests, die nur das Format prüfen (`tests/core/csg2_format.rs`). Verweise in `contextra-engine`, `contextra-types`, `contextra-crypto`, `contextra-text` und `benchmarks/` ziehen im jeweiligen Crate nach.
- **Nicht angetastet:** `MFW5`-WAL, `SSTable V5`, `MANIFEST` v3, die Schlüsselhülle `CSB1`, Text- und Vektorindex in der Engine, der Löschvertrag (`D-222`). Eine `ContextraError`-Variante wird nicht gestrichen. `txn/buffer.rs`, `tokio`, `ahash`, `rand` bleiben Sache von `B-537`; diese Entscheidung ändert daran nichts.
- **Reihenfolge:** erst `IndexCache` in der Engine (`B-536`) und Schritt 6 von `B-585` (`MANIFEST` v3 liest den Katalog aus Zeilen), dann Schritt 7 (`ACT7` entfernen, danach der `CSG2`-Schreiber), Lethe/FADE (`B-535`) ersetzt `purge_segments.rs`. Kein Zustand, in dem ein Löschweg fehlt.
- **Pflichttests vorher und nachher (`L-2`, `L-3`):** Derselbe Befehl auf dem letzten Stand vor und dem ersten Stand nach der Entfernung.
  1. Löschkanarie: `storebench canary-run <Ordner> 5000 <Punkte> own`, unverschlüsselt und verschlüsselt, `SIGKILL` an den Schreib- und Entfernungsstellen, Bytesuche über alle Dateien mit Positivkontrolle.
  2. `crates/contextra-engine/tests/erase_residue.rs` und die Store-Ziele `core` und `fault`. Die dekodierende Suche in `CSG2` wird durch eine gleich strenge für die Nachfolgedateien (`IndexCache`, `SSTable V5`) samt Positivkontrolle ersetzt, nicht gestrichen.
  3. Roter Test aus `B-557`: Eine Löschung schreibt nur Dateien neu, die das Dokument enthalten.
- **Abnahme:** Nachher 0 Treffer nach Fortsetzen, kein `Purged` mit Treffer, verschlüsselt erreicht `Purged` oder nennt den offenen Auftrag; kein Zähler schlechter als vorher. `rg -i 'csg2|act7'` findet im Produktionscode nichts. Zero-Panic-Gate, `contextra-arch-tests` und `erasure_gates.py` grün.

### F-2: Messskript `full_audit.py` streichen

- **Entfällt:** die Datei, der Eintrag `bench-audit` in `tools/ctx.py` und `tools/README.md`, der Satz in `tools/bench/README.md`, `FullAuditMediumTest` in `tools/tests/test_bench_validity.py`.
- **Nicht angetastet:** `bench_all.py`, `bench_micro.py`, `bench_scale.py`, `bench_overnight.py`, `bench_lib/`, vorhandene Belege unter `evidence/`.
- **Abhängigkeit:** keine. Mit dieser Entscheidung umgesetzt.
- **Abnahme:** `python3 tools/ctx.py checks` und `python3 -m unittest discover -s tools/tests` grün.

### F-3: überflüssige `unsafe`-Blöcke in `contextra-simd` und `contextra-sys`

Seit Rust 1.87 sind viele `std::arch`-Aufrufe innerhalb von `#[target_feature]`-Funktionen sicher.

- **Entfällt:** `#![allow(unused_unsafe)]` und jeder Block, den der Compiler danach als überflüssig meldet, samt seinem `// SAFETY:`-Kommentar.
- **Nicht angetastet:** Rechenlogik, Reihenfolge der Summation, öffentliche Schnittstellen, ungenutzte `u8`- und `f32_bytes`-Kerne, das Feature `simd-avx512`, jeder Block mit Zeiger- oder FFI-Operationen.
- **Reihenfolge:** nach der Löschkette (`D-224`); der Besitzer hat die Umsetzung in `simd`/`sys` parallel an einen eigenen Auftrag gegeben, sie darf die Löschkette nicht aufhalten.
- **Pflichttests vorher und nachher:** Tests beider Crates auf `x86_64`, Übersetzung für `aarch64` und mit `--features simd-avx512` (die Warnungen hängen vom Ziel ab), Unsafe-Gate in `tests/arch`; `simd_bench` als Kontrolle.
- **Abnahme:** keine `unused_unsafe`-Warnung auf allen drei Übersetzungen, Tests unverändert grün, kein neues `allow`.

## Abgelehnt

- Ungenutzte `u8`/`f32_bytes`-Kerne und AVX-512 löschen (`SPEC §3`, `D-208`, `SPEC-IMPL-8R`).
- `bench_all.py` streichen.
- RaBitQ streichen (`SPEC` plant es für 1.2).
- MCP-Dispatch, Batch und zweites Binary entfernen; Wechsel auf `rmcp` (jetzt).
- `redb` als Speicherkern (Klartext bleibt in freien Seiten); `fjall`, `sled` (keine belegte Löschzusage).
- SQLCipher als Ersatz für Crypto-Shred (ein Schlüssel je Datenbank).

## Offen

- LLM-Generierung entfernen (öffentliche API, `SPEC` plant Stufe 2 für 1.2).
- Globaler SQ8 (`B-373`, `B-375`).
- `bench_micro`, `bench_scale`, `bench_overnight`, `tools/baseline`, `results_old` (`B-1051`).
- **Speicherkern gegen `SQLite` als reinen KV-Speicher.** Entschieden wird mit dem Löschkanarien-Versuch (`storebench canary-run`): eine Tabelle `kv`, `WAL`, `synchronous=FULL`, `secure_delete=ON`, Merker und `wal_checkpoint(TRUNCATE)`; 5.000 Dokumente vor und nach der Kanarie, eine Altfassung, unverschlüsselt und verschlüsselt, `SIGKILL` an jeder Schreibstelle, danach Fortsetzen und Bytesuche.
  **Abbruchkriterium:** Ein Treffer nach dem Fortsetzen oder ein falsches `Purged` scheidet die Variante aus. Trifft es `SQLite`, ist `D-211` belegt und der Punkt endet. Bleibt `SQLite` bei 0 und der eigene Store nicht, wird `D-211` neu entschieden. Bestehen beide, entscheidet der Aufwand und der eigene Kern bleibt. Ein Befund, dessen Ursache bekannt und noch unbehoben ist, entscheidet nicht; nach der Behebung wird der Lauf wiederholt.

## Ergebnis des Löschkanarien-Versuchs (2026-12-24, `99dc2cab4`)

Protokoll: [`evidence/2026-12-24-loeschkanarie`](../../evidence/2026-12-24-loeschkanarie/README.md). Weder der eigene Store noch `SQLite` als KV hatte nach dem Fortsetzen einen Treffer oder ein falsches `Purged`, unverschlüsselt und verschlüsselt. Damit entscheidet der Aufwand: **Der eigene Kern bleibt, `D-211` gilt.** Damit ist der Punkt unter „Offen“ erledigt.

Der eigene Store ist darin nicht nachweislich besser: Nach den meisten Abbrüchen bleibt der Beleg `Unscanned` (`B-762`), und eine Einzellöschung schreibt ein Vielfaches. Für den verschlüsselten eigenen Store belegt die Bytesuche nur, dass kein Klartext entsteht. Ein neuer Versuch ist nötig, wenn diese Grenzen geschlossen werden sollen oder sich Löschweg oder Format ändern.

`SPEC` bleibt unverändert: Keine Festlegung widerspricht ihr. Offene Arbeit steht in der `BACKLOG.md` des jeweiligen Crates.
