# WP-7: Befund zu Schlüsselmaterial im Repository

**Stand:** HEAD `aa2d3fc` (main), 30.11.2026 · **Umsetzung WP-7B:** Basis-HEAD `1014edda5`, 01.12.2026
**Status:** Freigabe am 01.12.2026 erteilt und WP-7B umgesetzt. Alle 10 `.wal_integrity_key`-Dateien wurden als reine Wegwerf-Benchmark-`TempDir`-Schlüssel bestätigt (verifiziert über `evidence/bench-20261129T200542Z-bca05eadf/env.txt` und `crates/contextra-store/benches/wal_bench.rs` / `tools/contextra_bench_all.py`). Die betroffenen Verzeichnisse (`evidence/bench-20261129T200542Z-bca05eadf/tmp` und `evidence/bench-20261128T032417Z-ff2c2a41c/criterion`) wurden per `git rm -r --cached` (ohne History-Rewrite) aus dem Git-Index entfernt, in `.gitignore` ausgeschlossen und über `tools/check_git_hygiene.sh` in `.github/workflows/erasure-gates.yml` abgesichert.
**Methode:** `rg` und `git ls-files` auf dem Klon; kein Lauf von Code.

## Ergebnis in Kürze

| Prüfung | Ergebnis |
| --- | --- |
| Private Schlüssel (PEM), AWS-, GitHub-, Slack-, Google-API-Muster, `sk-…` | keine Treffer |
| Zertifikats-/Schlüsseldateien (`*.pem`, `*.key`, `id_rsa`, `.env` u. ä.) | keine |
| Benannte Zuweisungen (`secret`, `password`, `api_key`, …) mit Literal | 3 Treffer, alle Testdaten (siehe unten) |
| 64-stellige Hex-Literale | Testvektoren (`contextra-crypto/tests`) und SHA-256-Prüfsummen in `evidence/`; keine Schlüssel |
| **Versionierte `.wal_integrity_key`-Dateien** | **10 Dateien, je 32 Byte, 10 verschiedene Inhalte** |
| **Versionierte `SALT`-Dateien** | **9 Dateien, je 32 Byte** |

## Kernbefund: Klartext-WAL-Integritätsschlüssel im Index

Unter `evidence/` liegen Benchmark-Temp-Verzeichnisse (`…/tmp/.tmpXXXXXX/`) mit den Dateien `.wal_integrity_key`, `SALT`, `MANIFEST`, WAL und SST im Index.
`.wal_integrity_key` ist die Datei, in der `contextra-store` den HMAC-Schlüssel der WAL-Kette ablegt (`crates/contextra-store/src/wal/mod.rs:520`). 32 Byte entsprechen einem 256-Bit-Schlüssel im Klartext.

- Betroffene Verzeichnisse: `evidence/bench-20261129T200542Z-bca05eadf/tmp/…` und weitere Läufe unter `evidence/` (`git ls-files | rg '(^|/)\.wal_integrity_key$'`).
- Es handelt sich nach Entstehung um zufällige Schlüssel kurzlebiger Benchmark-Stores, nicht um Produktionsschlüssel. Das ist **eine Annahme aus dem Pfad**, nicht geprüft.
- Der Inhalt wurde in diesem Befund nicht ausgegeben.
- Die Dateien bleiben in der Git-Historie erhalten, auch wenn sie aus dem Index entfernt werden.

## Einordnung der übrigen Treffer

- `crates/contextra/src/builder.rs:455`: `"super_secret_master_key_12345"`, Testwert in einem Testmodul.
- `crates/contextra-engine/tests/metrics_instrumentation.rs:108`, `crates/contextra-ports/tests/erasure_ports.rs:185`: Marker-Strings für Leckage-Tests.
- Hex-Literale in `contextra-crypto/tests/rfc_vectors.rs` und `crypto_vectors_extended.rs`: öffentliche RFC-/Wycheproof-artige Testvektoren.

## Empfehlung (Umsetzungsstatus WP-7B)

1. **Erledigt:** Bestätigt, dass die 10 Schlüssel ausschließlich aus Wegwerf-Benchmark-Stores stammen (Freigabe 01.12.2026).
2. **Erledigt:** `evidence/bench-20261129T200542Z-bca05eadf/tmp` (59 Dateien inkl. 10 `.wal_integrity_key`) und `evidence/bench-20261128T032417Z-ff2c2a41c/criterion` (4 816 Dateien) per `git rm -r --cached` aus dem Index entfernt, `.gitignore` um `evidence/**/tmp/`, `evidence/**/criterion/` und `**/.wal_integrity_key` ergänzt sowie CI-Gate `tools/check_git_hygiene.sh` in `.github/workflows/erasure-gates.yml` aktiviert.
3. **Entschieden:** Kein Git-History-Rewrite, da reine Wegwerf-Testschlüssel.
4. **Erledigt:** Geprüft gegen `evidence/bench-20261129T200542Z-bca05eadf/env.txt`, `tools/contextra_bench_all.py` und `crates/contextra-store/benches/wal_bench.rs` — kein Bench-Lauf nutzt Betreiber-/Produktionsschlüssel.

## Nicht geprüft

- Git-Historie (der Klon ist flach, `--depth 1`).
- Binärinhalte der SST/WAL-Dateien auf eingebettetes Schlüsselmaterial.
- Entropie-basierte Scanner (`gitleaks`, `trufflehog`); nicht installiert.
