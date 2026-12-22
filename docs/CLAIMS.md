# Claims-as-Code (`WP-J`)

Verbindliches Register für alle externen Aussagen und Kennzahlen in `README.md`, `crates/contextra-store/README.md` und begleitenden Produktunterlagen.
Jede Kennzahl oder Sicherheits-/Haltbarkeitsaussage verweist auf eine `Claim-ID` in dieser Tabelle (`tools/checks/docs_consistency.py`, Gate `K12`).

Evidenzklassen wie im Repository: **V** verifiziert · **S** statisch geprüft · **H** Hypothese · **U** ungeprüft.

| Claim-ID | Aussage | Evidenz-ID | Klasse | Ablaufdatum |
| --- | --- | --- | --- | --- |
| `C-01` | Der Store-Kern (Format 8) ist gegen Prozessabsturz und Fehlerinjektion geprüft; Stromausfall-Festigkeit auf Blockgeräten und Dauerhaftigkeit bei 100.000 Dokumenten sind noch nicht nachgewiesen (Abnahme `B-539`, Zielarchitektur `O7 Single-Truth-8R` nach `D-211`). | `B-539`, `D-207`, `D-211`, `target/reports/storebench-acks/r.md` | V | 2027-03-05 |
| `C-02` | Öffentliche Fassade `Contextra` ist per Architektur-Gate `I-FAS-2` auf höchstens 20 öffentliche Methoden begrenzt. | `tests/arch/tests/fassade.rs` (`fas2_contextra_hoechstens_20_pub_fn`) | V | 2027-06-30 |
| `C-03` | Der Stdio-MCP-Server registriert 14 Tools in drei Rechte-Stufen. | `crates/contextra-mcp/src/tests.rs` (`EXPECTED_TOOLS`) | S | 2027-06-30 |
| `C-04` | Dauerhaftigkeit, Öffnungszeit und RSS bei 100.000 Dokumenten sind am HEAD nicht als Gate verifiziert (Abnahme `B-539` / `AB-4`). | `D-207 §5.1`, `B-539`, `B-1072` | U | 2027-03-05 |
| `C-05` | Speicherbedarf bei 100.000 Dokumenten ist nicht gemessen. Der bisher genannte Wert (94,1 MiB RSS, 17.12.2026, n = 1) stammt trotz des Namens `rss_100k_mib` aus einem Korpus mit 10.000 Chunks (`evidence/bench-20261217T125422Z-05f9a4334/harness/storebench.json`, `corpus_chunks`). | `docs/entscheidungen/D-207-store-kern.md`, Implementierer-Spez. §1 #8 | U | 2027-02-19 |
| `C-06` | `storebench`-Prozessabsturz-Lauf (30 Zyklen, 3.859 Quittungen, kleiner Korpus 200 Chunks) ohne Verlust; belegt Prozessabsturz (`SIGKILL`), keinen Stromausfall. | `target/reports/storebench-acks/r.md`, `D-207 §0.2` | V | 2027-03-05 |
| `C-07` | Öffnungszeit im `open()`-Mitschnitt: Median 325 ms (n = 7), davon ~27 ms Store-Kern, Rest Indizes und Datensatz-Scan. | `D-207 §0.2`, `B-1063` | S | 2027-02-19 |
