# WP-12 Restbefunde: contextra und contextra-engine (Facade und Engine)

**Paket:** `contextra` und `contextra-engine` (Auftrag 4 von 4)
**HEAD:** `868a64362cd2aecfa829adfc2c7831e43321c06d` (Referenz-HEAD des Auftrags; lokaler Branch `main` zeigt `868a643`, identischer Commit)
**Toolchain:** rustc/cargo 1.89.0 über conda-forge (`rust=1.89.0`), 1 vCPU, geteilte VM (siehe Messvalidität unten)
**Datum:** 2026-12-01

## 1. Befundübersicht

| # | Befund | Status | Zuständigkeit | Branch |
|---|---|---|---|---|
| 1 | `test_tdel_1_canary_bytes_erased_after_erase_purged` läuft in Timeout | **rot, HANDOFF** (Ursache außerhalb der Schreibzone) | contextra-store, contextra-types | dieser Branch (nur Evidence) |
| 2 | Tenant-Drop-Test gegen D-06 | Test korrigiert, zwei Tests **rot** (Ursache = Befund 1) | contextra-engine (Test) / Befund 1 | `wp12/b2-d06-namenssperre` |
| 3 | `open_compliance_profile_succeeds_without_license` | **rot, blockiert**: offene Produktentscheidung, ADR-Entwurf in der PR-Beschreibung | Produkt | `wp12/b3-compliance-adr` |
| 4 | `test_tdel_3_proof_verification_fails_with_invalid_key` ist ein Scheintest | **BLOCKED** und als solcher gekennzeichnet, Test unverändert grün | Entscheidung zur Dev-Abhängigkeit | `wp12/b4-tdel3-blocked` |
| 5 | Gesamtlauf der Stress-Schritte | ausgeführt, Ergebnisse unten | – | dieser Branch |

## 2. Rote Ausgabe vor der Arbeit (HEAD 868a64362, Debug)

```
cargo test -p contextra --locked --test deletion_e2e
  test_tdel_1_canary_bytes_erased_after_erase_purged   FAILED  Error: Elapsed(())  (60,5 s)
cargo test -p contextra --locked --test wiring_matrix
  open_compliance_profile_succeeds_without_license     FAILED  Internal("no valid activation found for feature ring Sovereign")
cargo test -p contextra-engine --locked --test tenant_index_persistence_reload
  test_tenant_drop_collection_invalidates_cache_and_clears_data  FAILED  Error: Erased
```

## 3. Befund 1: Ursachenkette (HANDOFF, keine Änderung in der Schreibzone)

Belegt durch Tracing-Probe (nur lokal, nicht committet) und Festplattenscan.

Beobachtung: Nach dem Purge fehlt das Canary physisch in allen Dateien des Datenverzeichnisses (0 Treffer). Die Verifikation meldet dennoch `remaining > 0` für `SsTableAllLevels`. Danach läuft der Job in `Failed` und wird nie `Completed` oder `Quarantined`. `erase(…, Purged)` wartet deshalb bis zum Timeout.

Die Kette hat vier Glieder, drei davon außerhalb der Schreibzone:

1. **Verifikation (contextra-store, Schweregrad hoch).** Die Residue-Zählung in `crates/contextra-store/src/scanner/sstable.rs:139` und `:170` lautet `is_residual = key.starts_with(&target_prefix) && !is_canary`. Der Präfix ist der **Tenant**-Präfix. Ein Dokument-Erase zählt damit jeden Tenant-Schlüssel als Rest, auch Collection-Metadaten, die legitim bestehen bleiben. **[H]**: Die Hypothese ist statisch belegt. Die Instrumentierung zur Laufzeitbestätigung war nicht erlaubt (Store-Schreibzone), deshalb wurde sie nicht ausgeführt.
2. **Klassifikation (contextra-types, `crates/contextra-types/src/erasure.rs:712`).** `ErasureError::kind()` ordnet `Layer { .. }` immer `Permanent` zu und ignoriert das innere `kind`. Der Verifikationspfad `crates/contextra-engine/src/erasure/driver.rs:293` erzeugt aber bewusst `Retryable`. Die Folge ist sofortige Quarantäne-Logik im ersten Versuch.
3. **Retry kann nicht fortfahren (contextra-store, `crates/contextra-store/src/erasure/mod.rs:1722-1730`).** `privileged_reader` akzeptiert nur `Gated | KeysDestroying | Purging | Verifying`, nicht `Failed`. `drive_job` leitet `Failed` aber in `purge_phase`, dessen erster Aufruf `privileged_reader` ist. Belegt durch Schrittlogs: Im zweiten Versuch erscheint kein `purge_phase start`, der Fehler `InvalidTransition` tritt davor auf.
4. **Quarantäne wird nicht persistiert (Engine, eigene Zone; Ursache im Store).** `crates/contextra-engine/src/erasure/driver.rs:340` ruft `let _ = self.kernel.fail(…)` auf und verwirft den Fehler. Der Store erlaubt `Failed → Failed` nicht (`crates/contextra-types/src/erasure.rs`, `can_transition_to`), und `fail` in `mod.rs:1646` setzt `Quarantined` erst ab Versuch 10. Der Job bleibt still in `Failed { layer: "SsTableAllLevels", attempt: 1 }`. `wait_purged` (`crates/contextra-engine/src/erasure/api.rs:37`) wartet nur auf `Quarantined` und hängt deshalb bis zum Timeout.

**Reproducer (minimal):** `crates/contextra/tests/deletion_e2e.rs::test_tdel_1_canary_bytes_erased_after_erase_purged` mit `cargo test -p contextra --locked --test deletion_e2e test_tdel_1` (60 s). Die Probe mit Schrittlogs liegt als Text in der PR-Beschreibung.

**Erwartete Korrektur (für den Store-Eigentümer):**
- (a) Residue-Zählung auf den Scope des Ziels einschränken (Dokument: nur der Dokumentschlüssel, Collection: nur deren Schlüsselraum). Collection-Metadaten nicht als Rest zählen.
- (b) `ErasureError::kind()` für `Layer { kind, .. }` das innere `kind` zurückgeben (`contextra-types`).
- (c) `privileged_reader` um `Failed` ergänzen, analog zu `begin_purge_inner` (`mod.rs:324`).
- (d) `fail` muss bei `Permanent` bzw. `ScopeViolation` in `Quarantined` übergehen dürfen. Die Engine-Seite (`driver.rs:340`) darf den Fehler dann nicht mehr verschlucken.

Nach (a) bis (c) ist der Test per Hypothese grün. Das ist nicht ausgeführt, weil die Schreibzone es verbietet.

## 4. Befund 2: D-06 (Namenssperre)

- **Belegt im Produktionscode:** Die Sperre ist real, aber über den Store-Schreibgate umgesetzt: `crates/contextra-store/src/lsm/ops/write.rs:404` liefert `ContextraError::Erased`, solange der Auftrag das Gate hält. `collection_for_tenant` selbst prüft die Sperre nicht explizit. Das Verhalten entspricht D-06, die Kopplung an `Completed` ist aber nur implizit über die Gate-Lebensdauer.
- **Dokumentationsabweichung:** `crates/contextra-engine/SPEC.md:59` nennt als Sperrende `Sealed`, D-06 (`docs/ENTSCHEIDUNGEN.md`) nennt `Completed`. Errata-Kandidat, nicht geändert.
- **Test:** `test_tenant_drop_name_locked_until_completed` ist **grün**. `test_tenant_drop_collection_invalidates_cache_and_clears_data` und `test_tenant_drop_name_reusable_after_completed` sind **rot**, weil der Job in `Failed` hängt (Befund 1).
- Ein erster Umbau scheiterte an einem zu kurzen Test-Timeout (Gated, Coalescing 5 min). Behoben durch `coalesce_window = 0` nur in den beiden Warte-Tests. Der Sperr-Test bleibt bewusst auf dem Default, damit die Vorbedingung „nicht Completed“ deterministisch ist.

## 5. Befund 3: Compliance-Profil ohne Lizenz (Produktentscheidung)

Ist-Zustand (Belege):

- `crates/contextra/src/performance_profile.rs:152`: `Compliance` setzt `feature_ring: FeatureRing::Sovereign`.
- `crates/contextra/src/builder.rs:376`: `Arc::new(OpenFastGate)` autorisiert den angeforderten Ring. `OpenFastGate` (`crates/contextra-ports/src/license.rs:93`) lässt nur `Fast` durch, alle anderen Ringe fallen auf `NotActivated`.
- Der Fehler wird im Builder in `ContextraError::Internal(e.to_string())` umgewandelt (`builder.rs` um Zeile 378). Der typisierte Fehler `LicenseRequired` in `performance_profile.rs:135` wird dort nicht verwendet.
- Widerspruch: `crates/contextra/API.md:29` nennt Lizenz-Gates „entfernt“ (`with_license_gate` ist ein No-op). Der Testkommentar in `crates/contextra/tests/wiring_matrix.rs:76` behauptet ein entferntes Lizenz-Gate. Der Code erzwingt es weiterhin.
- Der irreführende Kommentar im Builder (behauptete „alle Ringe lizenzfrei“) wurde auf den Ist-Zustand korrigiert (Branch `wp12/b3-compliance-adr`). Das Verhalten bleibt unverändert.

Entscheidung: **offen**. Ein ADR-Entwurf mit den Optionen A und B steht in der PR-Beschreibung. Der Test bleibt rot und wird nicht mit `#[ignore]` versteckt.

## 6. Befund 4: T-DEL-3 (Scheintest)

- `test_tdel_3_proof_verification_fails_with_invalid_key` (`crates/contextra/tests/deletion_e2e.rs:147`) erzeugt keinen Proof und prüft keine Verifikation.
- Die Facade (`crates/contextra/src`) und die Engine (`crates/contextra-engine/src`) enthalten **keinen** Aufruf von `DeletionProof`. Die Erzeugung lebt nur in `contextra-crypto`.
- `contextra` und `contextra-engine` deklarieren `contextra-crypto` weder als Dependency noch als Dev-Dependency. Ein echter Test ist ohne Änderung an `Cargo.toml` (Schreibverbot) nicht möglich. Eine neue öffentliche Facade-Funktion ist verboten (D-17).
- Der Test bleibt grün und unverändert, sein Kommentar kennzeichnet ihn als BLOCKED. Mutationsprobe „Verifikation immer Ok“: **NICHT ausgeführt**, es gibt keine Verifikation, die man mutieren könnte.

## 7. Befund 5: Gesamtlauf der Stress-Schritte

Ermittelt aus `tools/contextra_bench_all.py`, Funktion `make_stress` (Zeile 1308) und Registrierung (Zeile 1866): `cargo test --release -p <crate> --locked --no-fail-fast`, Kompilierung mit Isolierung kaputter Testziele, dann Varianten `par`, `t1` (`--test-threads=1`), `t2n` (`--test-threads=2×CPU`) und `ign` (`--include-ignored --test-threads=1`). Der Orchestrator fährt im Kernprofil mindestens 6 Läufe je Crate. Ich habe je Modus **einen** Lauf mit den gleichen Argumenten ausgeführt. Das ist auf 1 vCPU vertretbar.

| Crate | Build | par | t1 | t2n | ign |
|---|---|---|---|---|---|
| contextra | 963 s, RC 0 | RC 101, 61 s | RC 101, 62 s | RC 101, 61 s | RC 101, 80 s |
| contextra-engine | 2749 s, RC 0 | RC 101, 73 s | RC 101, 135 s | RC 101, 71 s | RC 101, 133 s |

Ergebnisse je Modus (Anzahl, belastbar, weil deterministisch):

- contextra: genau zwei rote Tests in jedem Modus (`test_tdel_1_canary_bytes_erased_after_erase_purged`, `open_compliance_profile_succeeds_without_license`). Der Canary-Test zeigt in `par` und `t2n` zusätzlich „has been running for over 60 seconds“.
- contextra-engine: in jedem Modus genau zwei rote Tests (`test_tenant_drop_collection_invalidates_cache_and_clears_data`, `test_tenant_drop_name_reusable_after_completed`). Summe 245 bestanden, 2 rot, 0 ignoriert.

Laufzeiten sind **orientierend** (geteilte VM, nicht validiert, Swap unbekannt, D-03). Die Pass-/Fail-Zahlen sind belastbar, weil sie nicht von der Hardware abhängen.

## 8. Rote Tests am HEAD dieser Zone (Tabelle)

| Test | Crate | Ursache | Zuständigkeit |
|---|---|---|---|
| `test_tdel_1_canary_bytes_erased_after_erase_purged` | contextra | Befund 1 (Kette 1 bis 4) | contextra-store, contextra-types, Engine-Fehlerpfad |
| `open_compliance_profile_succeeds_without_license` | contextra | Befund 3, OpenFastGate verweigert Sovereign | Produktentscheidung |
| `test_tenant_drop_collection_invalidates_cache_and_clears_data` | contextra-engine | Befund 1 (Job hängt in Failed) | contextra-store |
| `test_tenant_drop_name_reusable_after_completed` | contextra-engine | Befund 1 (Job hängt in Failed) | contextra-store |

Nicht rot, aber als Scheintest gekennzeichnet: `test_tdel_3_proof_verification_fails_with_invalid_key` (Befund 4).

## 9. Lint-Zählung (Clippy)

Befehl: `cargo clippy -p contextra -p contextra-engine --all-targets --no-deps --keep-going`.

- Ohne `--no-deps` bricht Clippy am HEAD schon im Abhängigkeitsgraph ab. `contextra-crypto` (Lesezone) hat 12 `deny`-Fehler (`clippy::indexing_slicing`, `audit_chain.rs:267,408`, `deletion_proof/chain.rs:17` u. a.).
- Mit `--no-deps --keep-going` vor und nach den Änderungen: **112 Warnungen, 14 Fehler** (Fehler etwa `unreachable!` in `crates/contextra/tests/type_identity_test.rs:49,52,54`).
- Zwischenstand nach der ersten Umschreibung: 114 (zwei `disallowed_methods` für `Instant::now` im neuen Test). Behoben durch `tokio::time::timeout`. Zählung danach wieder 112, also nicht erhöht.

## 10. Ausgeführt versus nicht ausgeführt

**Ausgeführt:**
- `cargo test -p contextra --locked --no-fail-fast` (Debug), Endstand: genau die zwei erwarteten Rotfälle.
- `cargo test -p contextra-engine --locked --no-fail-fast` (Debug): genau die zwei Rotfälle des Tenant-Tests. Die Datei wurde nach der letzten Umschreibung erneut einzeln ausgeführt.
- Release-Läufe `par`, `t1`, `t2n`, `ign` für beide Crates.
- `cargo fmt --check -p contextra-engine` (grün).
- Diagnoseprobe und Schrittlogs (lokal, nicht committet, Probe-Quelle außerhalb des Repos gesichert).

**Nicht ausgeführt:**
- Mutationsprobe „erase(Purged) durch no-op ersetzt“ (Befund 1): Der Test ist ohnehin rot; eine Probe liefert vor dem Store-Fix keine Aussage.
- Mutationsprobe für T-DEL-3: keine Verifikation vorhanden.
- Laufzeitbestätigung der Residue-Hypothese (Befund 1, Punkt 1): Instrumentierung der Store-Datei verweigert. Nur statisch belegt, als [H] markiert.
- Vollständiger Orchestrator `tools/contextra_bench_all.py` mit 6 bis 7 Läufen je Kern-Crate: auf 1 vCPU nicht sinnvoll. Stattdessen je Modus ein Lauf.
- `cargo clippy` ohne `--no-deps`: scheitert am HEAD in `contextra-crypto`.
- `cargo check --workspace --locked` und `cargo test -p contextra --all-features`: nicht ausgeführt.

## 11. Messvalidität (D-03)

Diese VM ist geteilt und 1 vCPU. Alle Laufzeiten sind orientierend. Pass-/Fail-Zahlen, Lint-Anzahlen und die Ursachenketten sind hardwareunabhängig und damit belastbar.
