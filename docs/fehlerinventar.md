# Contextra – Fehlerinventar (konsolidiert)

**Stand:** 2026-12-08 (Zuordnung Rev. 13 in §0), Befundtexte HEAD `d73cbe0c87e6cfa14023294341dafaf13a5a291d`. **Rang:** informativ (Befundliste). Entscheidungen stehen nur in `docs/ENTSCHEIDUNGEN.md`, Normtext nur in `docs/SPEC.md`, Diagnoseaufträge nur im Register §2 (`PA-xx`). Dieses Inventar ist die **einzige** Befundliste; neue Befunde werden hier angehängt.

**Zusammengeführt aus** (die ersten beiden Originale über `git show d73cbe0c8:docs/…`; das vertiefte Inventar war nie eingecheckt und ist vollständig hier aufgegangen):

| Quelle | Prüfstand | ID-Raum hier |
| --- | --- | --- |
| Schwachstellen-Inventar (verifiziert), 07.12.2026 | Klon `2ac8f50`, Evidenz `evidence/` (23 Läufe), `clippy --lib --bins` | `SV-01`…`SV-08`, `A1`…`A10`, `B1`…`B5`, `C1`…`C4`, `D1`…`D7`, `E1`…`E8`, `F1`…`F10` |
| Fehlerinventar v2, 06.12.2026 | Klon `c385a95`, Benchmark-Evidenz 28.11.–06.12. | `BX-01`…`BX-22`, `U-02`, `Audit F-xx` (Audit-Befundliste `fbd159d`), `Spez. P-xx/D-xx` (Inventar v3 `420a6e1`) |
| Fehler- und Schwachstellen-Inventar (vertieft, Rev. 2), 07.12.2026 | Audit `evidence/audit-20261207T025943Z-357fd4207`, HEAD `d997920` | im Original `F-01`…`F-22`, `N-01`…`N-07`, `S-01`…`S-06`, `H-01`…`H-03`, `T-01`; hier mit Präfix **`AU-`** (`AU-F01`, `AU-N01`, …), weil `F-xx` mit `Audit F-xx` und `N-x` mit dem Rev.-11-Auftrag kollidiert |
| Architektur-Neuentscheidung Rev. 9, 05.12.2026 (Befundteil) | HEAD `ad9f3cd99`, statisch | `A-01`…`A-22` (mit Bindestrich; nicht zu verwechseln mit `A1`…`A10`) |
| Rev.-11-Prüfung, 08.12.2026 | HEAD `d73cbe0c8` | `R11-01`…`R11-07` |
| Konzeptabgleich `docs/concepts/ACTA-SPEC-FINAL.md` und `SPEC(20).md`, 08.12.2026 | HEAD `d73cbe0c8`, statisch | `KA-01`…`KA-05` |

**Schwere:** **P0** blockiert eine Kernzusage (Durability, Speicherstabilität, Abnahme) · **P1** Korrektheit oder fehlender Beleg für eine Kernzusage · **P2** Qualitäts- oder Prozessmangel · **P3** Nebenbefund. Umrechnung der Quellskalen: K → P0, H → P1, M → P2, N → P3.

**Stand-Spalte:** ✔ Code = am genannten HEAD gelesen · ✔ Lauf = ausgeführt · Evidenz = aus fremdem Lauf, nicht reproduziert · Hypothese = plausibel, ungeprüft. „HEAD“ ohne Hash meint `d73cbe0c8`.

**Lösungs-Spalte:** Register-Eintrag (`D-xx`) und Paket aus `SPEC` §11. Befunde in Modulen, die `V3` löscht, werden nicht geflickt (Register Rev. 11, Regel „Wurzel statt Symptom“).

---

## 0. Zuordnung Register Rev. 13

*Ergänzt 08.12.2026 (`D-116`). Jeder Befund aus §1 hat hier Status, Entscheidung, Arbeitspaket (SPEC §11) und `PLAN.md`-Schritt (`S` = Schritt in §10 der genannten `PLAN.md`). „Geschlossen“ heißt: am HEAD erledigt oder durch eine Entscheidung gegenstandslos; der Befund bleibt in §1 stehen, damit keine Kennung verloren geht. Befunde aus §2 sind bereits geschlossen. Das alte Paket `V2` ist aufgegangen; `V3` ist in `V3E` (Engine) und `V3R` (Store-Reste) geteilt.*

| Abschnitt | ID | Status Rev. 13 | Entscheidung | WP | `PLAN.md` |
| --- | --- | --- | --- | --- | --- |
| 1.1 | `A-01` | offen | `D-140` | `V1` | `contextra-engine` S4 |
| 1.1 | `A-02` | offen | `D-140`, `D-136` | `V1`, `V4` | `contextra-engine` S4; `contextra-store` S10 |
| 1.1 | `A-03` | offen (`seq_log` am HEAD in 9 Dateien) | `D-132` | `V1` | `contextra-vector` S2 |
| 1.1 | `A-04` | offen | `D-132` | `V1` | `contextra-vector` S2 |
| 1.1 | `A-05` | offen | `D-140`, `D-118` | `V3E` | `contextra-engine` S1–3 |
| 1.1 | `A-06` | offen | `D-140`, `D-118` | `V3E` | `contextra-engine` S1–3 |
| 1.1 | `A-07` | offen | `D-140`, `D-118` | `V3E` | `contextra-engine` S1–3 |
| 1.1 | `A-08` | offen, entfällt mit `transaction/` | `D-140` | `V3E` | `contextra-engine` S3 |
| 1.1 | `A-09` | offen | `D-140`, `D-118` | `V3E` | `contextra-engine` S1–3 |
| 1.1 | `A-10` | offen | `D-140`, `D-118` | `V3E` | `contextra-engine` S1–3 |
| 1.1 | `A-11` | offen | `D-140`, `D-118` | `V3E` | `contextra-engine` S1–3 |
| 1.1 | `E6` | offen | `D-140`, `D-118` | `V3E` | `contextra-engine` S1–3 |
| 1.1 | `E7` | offen | `D-140`, `D-118` | `V3E` | `contextra-engine` S1–3 |
| 1.1 | `A-12` | offen | `D-140`, `D-94` | `V1` | `contextra-engine` S4 |
| 1.1 | `D3` | offen | `D-140` | `V1` | `contextra-engine` S4 |
| 1.1 | `D4` | offen | `D-94` | `V1` | `contextra-store` S6 |
| 1.1 | `Audit F-12` | Hypothese | `D-140` | `V1`, `V3E` | `contextra-engine` S1, 4 |
| 1.1 | `A-22` | entschieden (Produktaussage) | `D-75`, `D-137` | `F4.2` | `contextra-checkpoint` S3 |
| 1.1 | `R11-05` | offen | `D-88`, `D-140` | `F2.4` | `contextra-engine` S6 |
| 1.1 | `R11-04` | offen | `D-97` | `V0` | `contextra-store` S1 |
| 1.2 | `A1` | offen, Nachweis gegen `MFW5` | `D-136` | `V0` → `V3R` | `contextra-store` S1, 4 |
| 1.2 | `A2` | offen, Nachweis gegen `MFW5` | `D-136` | `V0` → `V3R` | `contextra-store` S1, 4 |
| 1.2 | `A3` | offen, Nachweis gegen `MFW5` | `D-136` | `V0` → `V3R` | `contextra-store` S1, 4 |
| 1.2 | `A4` | offen, Nachweis gegen `MFW5` | `D-136` | `V0` → `V3R` | `contextra-store` S1, 4 |
| 1.2 | `A5` | offen, Nachweis gegen `MFW5` | `D-136` | `V0` → `V3R` | `contextra-store` S1, 4 |
| 1.2 | `A6` | offen, Nachweis gegen `MFW5` | `D-136` | `V0` → `V3R` | `contextra-store` S1, 4 |
| 1.2 | `A7` | offen | `D-116` | `V0` + `V3E` | `contextra-store` S1; `tests/e2e` S1 |
| 1.2 | `A8` | Evidenz (`PA-28`) | `D-116` | `V0` | `contextra-store` S1 |
| 1.2 | `A9` | offen, Nachweis gegen `MFW5` | `D-136` | `V0` → `V3R` | `contextra-store` S1, 4 |
| 1.2 | `R11-02` | offen (`T-APPLY-1`) | `D-90` | `V0` | `contextra-store` S1 |
| 1.2 | `R11-03` | offen (`T-QUAR-1`) | `D-91` | `V0` | `contextra-store` S1 |
| 1.2 | `R11-06` | Benennung entschieden | `D-91` | `V3R` | `contextra-store` S4 |
| 1.2 | `Audit F-02` | offen | `D-84`, `D-129` | `F1.3` | `contextra-sys` S2 |
| 1.2 | `Spez. D-08` | offen | `D-129` | `F1.5`, `V4` | `contextra-store` S10 |
| 1.2 | `AU-F14` | offen | `D-117` (`PA-39`) | `F3.2` | `contextra-store` S11 |
| 1.2 | `KA-03` | offen | `D-98` | `F1.4` | `contextra-store` S8 |
| 1.3 | `AU-N01` | erledigt über `ST-18` | `D-116` | – | – |
| 1.3 | `AU-N02` | offen | `D-55`, `D-90` | `V3E` | `contextra-store` S2 |
| 1.3 | `AU-F01` | offen | `D-133` | `F3.5` | `contextra-text` S2 |
| 1.3 | `AU-N03` | offen | `D-136` | `V4` | `contextra-store` S10 |
| 1.3 | `A-13` | offen | `D-136` | `V4` | `contextra-store` S10 |
| 1.3 | `A-14` | offen | `D-136` | `V4` | `contextra-store` S10 |
| 1.3 | `C1` | offen | `D-85` | `F1.4` | `contextra-store` S8 |
| 1.4 | `B1` | Store: kein Observer mehr in `store/src` (08.12.); Rest prüfen | `D-82` | `V3R` | `contextra-store` S4 |
| 1.4 | `B2` | wie `B1` | `D-82` | `V3R` | `contextra-store` S4 |
| 1.4 | `B3` | wie `B1` | `D-82` | `V3R` | `contextra-store` S4 |
| 1.4 | `B4` | wie `B1` | `D-82` | `V3R` | `contextra-store` S4 |
| 1.4 | `B5` | offen | `D-85` | `F1.1` | alle (Clippy-Nullstand) |
| 1.5 | `BX-03` | offen | `D-136` | `V3R` | `contextra-store` S5 |
| 1.5 | `C2` | offen | `D-136` | `V3R` | `contextra-store` S5 |
| 1.5 | `C3` | entfällt mit SSI-Rückbau | `D-83` | `V3E` | `contextra-engine` S3 |
| 1.5 | `KA-05` | offen | `D-103` | `V1` | `contextra-store` S6 |
| 1.6 | `Spez. P-02` | offen | `D-122` | `F3.4` | `contextra-vector` S3; `contextra-bench` S4 |
| 1.6 | `A-16` | offen | `D-132` | `V1` | `contextra-vector` S1–2 |
| 1.6 | `Audit F-07` | offen | `D-120`, `D-124` | `F3.3` | `contextra-infer-http` S4 |
| 1.6 | `A-21` | offen | `D-140`, `D-123` | `F2.3` | `contextra-engine` S10 |
| 1.6 | `Spez. P-12` | offen | `D-120` | `V1` | `contextra-engine` S5 |
| 1.6 | `A-17` | offen | `D-134` | `V5` | `contextra-graph` S3 |
| 1.6 | `A-18` | offen | `D-134` | `V5` | `contextra-graph` S3 |
| 1.6 | `A-19` | offen | `D-139`, `D-140` | `F0.4` | `contextra-engine` S7; `contextra-ingest` S2 |
| 1.6 | `A-20` | offen | `D-140`, `D-118` | `V3E` | `contextra-engine` S1–3 |
| 1.6 | `Spez. P-03` | offen | `D-134` | `F3.7` | `contextra-graph` S3 |
| 1.6 | `AU-N06` | ✔ 2026-12-11 (graph `G6`) | `D-134` | `F3.7` | `contextra-graph` S3 |
| 1.6 | `AU-N07` | Hypothese | `D-134` | `F3.7` | `contextra-graph` S3 |
| 1.6 | `AU-F03` | offen | `D-134` | `F3.7` | `contextra-graph` S3 |
| 1.6 | `AU-F06` | offen | `D-122` | `F3.4` | `contextra-bench` S4 |
| 1.6 | `AU-F18` | offen | `D-122` | `F3.4` | `contextra-bench` S4 |
| 1.6 | `BX-13` | offen | `D-136` | `F3.2` | `contextra-store` S11 |
| 1.6 | `BX-17` | offen | `D-121` | `F2.5` | `contextra-bench` S3 |
| 1.7 | `AU-S01` | offen | `D-131` | `F1.6` | `contextra-crypto` S4 |
| 1.7 | `Spez. D-06` | offen (`PA-32`) | `D-131` | `F1.6` | `contextra-crypto` S2 |
| 1.7 | `AU-S03` | entschieden: Loopback-Default, IP-Pinning beim Verbinden | `D-125`, `D-138` | `F0.2` | `contextra-infer-http` S2 |
| 1.7 | `AU-S04` | entschieden: Egress-Ereignis in `doctor`, Audit-Sink an bei Fernzugriff | `D-125` | `F0.2` | `contextra-infer-http` S2 |
| 1.7 | `R11-07` | offen | `D-93` | `F1.1` | `tests/arch` S– |
| 1.8 | `BX-01` | offen | `D-116`, `D-143` | `F0.4` | `contextra-cli` S2; `tests/e2e` S1 |
| 1.8 | `BX-02` | offen | `D-148` | `F4.1` | `contextra-bench` S2–5 |
| 1.8 | `BX-09` | offen | `D-113`, `D-116` | `F0.5` | `tests/arch` S1; CI |
| 1.8 | `F2` | offen | `D-85` | `F1.1` | alle |
| 1.8 | `Audit F-01` | offen | `D-113` | `F0.5` | CI |
| 1.8 | `Audit F-17` | offen | `D-148` | `F4.1` | `contextra-bench` S2 |
| 1.8 | `Audit F-20` | offen | `D-146` | `F0.5` | `tests/arch` S1 |
| 1.8 | `Audit F-26` | offen | `D-98` | `F1.4` | `contextra-store` S8 |
| 1.8 | `Audit F-28` | offen | `D-113` | `F0.5` | CI |
| 1.8 | `Audit F-29` | offen | `D-134` | `F1.7` | `contextra-graph` S1 |
| 1.8 | `Audit F-18` | offen | `D-126` | `F1.5` | `contextra-types` S4 |
| 1.8 | `AU-T01` | bestätigt am HEAD (`W-136`) | `D-117` (`PA-38`) | `F3.4` | `contextra-bench` S4 |
| 1.8 | `AU-N05` | offen | `D-148` | `F4.1` | `contextra-bench` S2 |
| 1.8 | `AU-F08` | offen | `D-113` | `F0.5` | CI |
| 1.8 | `AU-F09` | Hygiene | `D-126` | `F1.3` | `contextra-types` S1 |
| 1.8 | `AU-F10` | geschlossen: `LICENSE-APACHE`, `LICENSE-MIT` vorhanden (08.12.) | – | – | – |
| 1.8 | `AU-F11` | Hygiene | `D-136` | `V3R` | `contextra-store` S4 |
| 1.8 | `AU-F12` | entschieden: Binary nicht anlegen, Verweise entfernen | `D-148` | `F4.1` | `contextra-bench` S2 |
| 1.8 | `AU-F17` | offen | `D-38` | `F0.5` | `contextra-bench` S2 |
| 1.8 | `AU-F20` | entschieden: Reifegrad nur in SPEC §3.1 (E/C/T/M) | `D-107`, `D-108` | `F0.5` | `tests/arch` S1 |
| 1.8 | `AU-F21` | offen | `D-142` | `F1.8` | `contextra-mcp` S1 |
| 1.8 | `AU-F22` | Hygiene | `D-85` | `F1.1` | alle |
| 1.8 | `KA-01` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.8 | `KA-02` | offen | `D-102` | `F1.2`, `V4` | `contextra-store` S7 |
| 1.9 | `BX-15` | teilweise | `D-113` | `F0.5` | CI |
| 1.9 | `BX-21` | offen | `D-38` | `F0.5` | `contextra-bench` S2 |
| 1.9 | `BX-12` | offen | `D-38` | `F4.1` | `contextra-bench` S2 |
| 1.9 | `BX-10` | offen | `D-87` | `F0.5`, `F3.2` | `contextra-store` S11 |
| 1.9 | `BX-14` | offen | `D-113` | `F0.5` | CI |
| 1.9 | `BX-22` | offen | `D-113` | `F0.5` | CI |
| 1.9 | `BX-16` | offen | `D-87` | `F4.1` | `contextra-sys` S4 |
| 1.9 | `AU-F13` | Hypothese (`PA-37`) | `D-117` | `F4.1` | `contextra-sys` S4 |
| 1.9 | `AU-F15` | offen | `D-117` (`PA-37`) | `F4.1` | `contextra-bench` S2 |
| 1.9 | `AU-F19` | teilweise | `D-38` | `F4.1` | `contextra-bench` S2 |
| 1.9 | `AU-H01` | offen | `D-148` | `F4.1` | `contextra-bench` S2 |
| 1.9 | `AU-H03` | entschieden: Tempdir-Prüfung | `D-117` (`PA-37`) | `F4.1` | `contextra-bench` S2 |
| 1.10 | `F5` | offen | `D-85` | `F1.4` | `contextra-store` S8 |
| 1.10 | `F6` | offen | `D-140`, `D-118` | `V3E` | `contextra-engine` S1–3 |
| 1.10 | `F7` | offen | `D-87` | `F1.1` | alle |
| 1.10 | `F8` | offen | `D-87` | `F0.5` | CI |
| 1.10 | `F10` | entschieden: Zählung durch Arch-Gate `sync_all` ersetzt | `D-109` | `F0.5` | `contextra-sys` S1 |
| 1.10 | `Audit F-30` | offen | `D-85` | `F1.4` | `contextra-sys` S3 |
| 1.10 | `Audit F-31` | übernommen | `D-84` | `V4` | `contextra-store` S10 |
| 1.10 | `Audit F-14` | offen | `D-87` | `F3.1` | `contextra-types` S1 |
| 1.10 | `Audit F-21` | entschieden: `API.md` ist generiert (Rang 6), Verweise beim Neuerzeugen weg | `D-119` | `F1.8` | `contextra-mcp` S1 |
| 1.10 | `KA-04` | offen | `D-101` | `F0.5` | CI (`check_wording.py`) |
| 1.11 | `ST-00a` | geschlossen (erledigt, Test `st00`; `D-116`) | `D-103` | – | – |
| 1.11 | `ST-00b` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-01` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-06` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-02` | offen | `D-136`, `D-140` | `V3E` | `contextra-store` S2; `contextra-engine` S2 |
| 1.11 | `ST-03` | teilweise | `D-136` | `V3E` | `contextra-engine` S1 |
| 1.11 | `ST-04` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-05` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-07` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-08` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-09` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-10` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-11` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-12` | offen | `D-99` | `F1.2` | `contextra-store` S7 |
| 1.11 | `ST-13` | offen (Korrektur ohne Rot-Test) | `D-136` | `V3E` | `contextra-store` S2 |
| 1.11 | `ST-14` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-15` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-16` | offen | `D-136` | `F1.4` | `contextra-store` S8 |
| 1.11 | `ST-17` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-18` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-19` | teilweise | `D-136` | `V4` | `contextra-store` S10 |
| 1.11 | `ST-20` | offen | `D-136` | `F3.2` | `contextra-store` S11 |
| 1.11 | `ST-21` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-22` | offen | `D-136` | `V3R` | `contextra-store` S4 |
| 1.11 | `ST-23` | offen | `D-136` | `V3R` | `contextra-store` S4 |
| 1.11 | `ST-24` | erledigt im Register (`D-112`); Typname offen | `D-112` | `V3R` | `contextra-store` S4 |
| 1.11 | `ST-27` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-25` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-26` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-28` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-29` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-30` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-31` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-32` | geschlossen (erledigt am HEAD, Eintrag §1.11) | `D-116` | – | – |
| 1.11 | `ST-33` | offen | `D-142` | `F1.8` | `contextra-mcp` S1 |
| 1.11 | `ST-34` | entschieden: `relate_n_ary` entfällt mit `hyperedge` | `D-134` | `F1.7` | `contextra-graph` S1 |
| 1.11 | `ST-35` | offen, entfällt mit `transaction/` | `D-140` | `V3E` | `contextra-engine` S3 |
| 1.11 | `ST-36` | offen | `D-140` | `V3E` | `contextra-engine` S1 |
| 1.11 | `ST-37` | offen | `D-136` | `V4` | `contextra-store` S10 |

**Summe:** 159 Befunde aus §1; davon 28 geschlossen, 131 mit Paket und Plan-Schritt. Keine Kennung ohne Zuordnung (`docs_consistency.py` prüft die Kennungen, die Vollständigkeit dieser Tabelle prüft `08-rev13-abdeckung-und-bericht.md` §1).

---

## 1. Offene Befunde

### 1.1 Commit-Modell, Saga, Sichtbarkeit

| ID | Alias | Schw. | Befund | Ort | Stand | Lösung |
| --- | --- | --- | --- | --- | --- | --- |
| `A-01` | `SV-01`, `D1` | P1 | Zwei Uhren: HNSW stempelt `insert_seq = tx.inner()` (Engine-TxId), Abfragen pinnen die LSM-Sequenz je Operation. Der Hybridpfad ruft `search_filtered` ohne Sequenz und filtert erst bei der Hydration. `do_delete` entfernt sofort global (`core_rebuild.rs:423-427`) | `vector/hnsw/vector_index_impl.rs:290`, `store/lsm/ops/write.rs:597-598`, `engine/collection/search/filtered.rs:219` | ✔ Code HEAD | `D-66`, `D-79`; `V1` |
| `A-02` | – | P1 | Nach jedem Neustart tragen alle Vektoren dieselbe `insert_seq` (ein `allocate_tx` für den ganzen Aufbau) | `engine/collection/mod.rs:585-609` | ✔ Code `ad9f3cd99` | `D-66`, `D-69`; `V1`/`V4` |
| `A-03` | `SV-06`, `D5` | P1 | Snapshot-Suche kopiert das ganze `seq_log` und prüft jeden Kandidaten mit Vollscan; `rfind` je Insert | `vector/hnsw/seq_log.rs:164-211`, `vector_index_impl.rs:346-351` | ✔ Code `2ac8f50` | `D-68`, `D-79`; `V2` (`seq_log` entfällt) |
| `A-04` | – | P2 | `compact_seq_log` ohne Produktionsaufrufer, Protokoll wächst unbegrenzt | `vector/hnsw/types.rs:663` | ✔ Code `ad9f3cd99` | `D-68`; `V2` |
| `A-05` | `SV-02`, `E1` | P0 | Vier durable Store-Commits je Transaktion (Intent, Daten, Stage-1, Committed), ≈ 23 ms je Dokument bei `Synced`; Gate „≥ 2000 Chunks/s“ strukturell unerreichbar. Daten werden vor dem Committed-Marker sichtbar | `engine/transaction/db_transaction_commit.rs:224-399` | ✔ Code `2ac8f50` | `D-67`, `D-80`; `V3` |
| `A-06` | – | P1 | Text-Postings in einem fünften `commit` nach dem Daten-Commit; Kommentar „atomically across all 4 indices“ falsch | `db_transaction_commit.rs:262,299`; `text/inverted/index_struct.rs:768-771` | ✔ Code `ad9f3cd99` | `D-67`; `V3` |
| `A-07` | `SV-03`, `E2` | P1 | Kompensation löscht Index-Einträge statt den Vorzustand herzustellen; Delete-Fehler nur geloggt | `engine/transaction/compensating_actions.rs:255-330` | ✔ Code `2ac8f50` | `D-67`; `V3` (Rückbau) |
| `A-08` | `E4` | P2 | `CompensateGraphAction` nach dem letzten fehlbaren Schritt eingereiht, unerreichbar | `db_transaction_commit.rs:336-351` | ✔ Code `2ac8f50` | `V3` (Rückbau) |
| `A-09` | `E1`, `E5` | P1 | Stage-/Committed-Marker-Fehler verschluckt (`if let Ok`, `let _ =`, Ersatzmarker `b"{}"`), `commit` meldet `Ok(())`; `scan_pending_intents` deutet unlesbare Marker als „nicht pending“ | `db_transaction_commit.rs:285-305,357-399`; `transaction/cleanup.rs:111,115`; `lifecycle.rs:397-410` | ✔ Code `2ac8f50` | `D-67`, `D-89`; `V3` |
| `A-10` | `E3` | P2 | HNSW-Kompensation mit fest `TenantId::try_new(1).unwrap_or_default()` | `db_transaction_commit.rs:325` | ✔ Code HEAD | `V3` (Rückbau); bis dahin `D-93` Kategorie `v3-rueckbau` |
| `A-11` | `SV-05`, `E8` | P2 | Committete Intents nie gelöscht, Start scannt alle `__tx_intent:` | `contextra_impl/lifecycle.rs:394-436`; Löschpfade nur `collection/maintenance.rs:239,368` | ✔ Code `2ac8f50` | `D-67`, `D-92`; `V3` |
| `E6` | – | P2 | `__tx_intent:`-Schlüssel pauschal der Collection „default“ zugeordnet; `CommitIntent::Pending` ohne Collection-Feld | `lifecycle.rs:231-245` | ✔ Code `c1bde28` | gegenstandslos mit `D-92` (keine Intent-Auflösung); `V3` |
| `E7` | – | P2 | Hartes 30-s-Timeout bei `repair_on_open`; Open scheitert, Recovery beginnt neu | `lifecycle.rs:218-229` | ✔ Code `2ac8f50` | `D-92`; `V3` |
| `A-12` | `D2` | P2 | Drei Lesezugriffe vor jedem Insert, Altwerte mit `u64::MAX` statt Tx-Snapshot; `get_at_seq_tracked(…, u64::MAX)` liest „neueste“, Laden von `current_seq` und Registrierung nicht atomar | `engine/collection/crud/insert.rs:323,344-362` (`:349,353`), `update.rs`, `delete.rs:52,56`, `links.rs:40-149`, `relate.rs:38`, `store/lsm/ops/read.rs:34-47` | ✔ Code HEAD (`insert.rs:349,353`) | `D-66`, `D-79`, `D-94`; `V1` |
| `D3` | – | P2 | `scan_prefix_tracked` nimmt je Scan einen frischen Snapshot; zwei Scans einer Tx sehen verschiedene Stände | `store/lsm/ops/read.rs:49-67` | ✔ Code `2ac8f50` | `D-71`, `D-79`; `V1` |
| `D4` | `Audit F-08` (Rest) | P2 | `TxId::new(u64::MAX)` als Ersatzkontext im Query- und Exportpfad: fehlender Kontext wird still „spätester Stand“ | `engine/collection/query_builder/builder_exec.rs:177`, `engine/src/export.rs:151` | ✔ Code HEAD | `D-94`; `V1` |
| `Audit F-12` | – | P1 | `get_at_seq` filtert mit `last_committed_tx`, die getrackte Variante klemmt auf `last_applied_seq`; ob ein committeter, nicht angewendeter Commit sichtbar wird, ist offen | `store/lsm/ops/read.rs:~86` | Hypothese | entfällt mit `D-79`/`D-80` (publizierte Sequenz als einzige Quelle); `V1`/`V3` |
| `A-22` | – | P1 | Checkpoint-Aufbewahrung und Löschgarantie schließen sich aus; ein Versprechen „Checkpoint belegt Inhalt und Löschung“ ist falsch | `engine/erasure/registry.rs:12-19`, `store/erasure/journal.rs:198` | ✔ Code `ad9f3cd99` | `D-75` (entschieden, Produktaussage) |
| `R11-05` | – | P1 | `SPEC` §5.1 Idempotenz macht `upsert` bei gleichem `content_hash` + Fingerprint zum No-op, auch wenn `acl_labels`/`source` sich ändern; Slot-Reuse-Schlüssel deckt `r:{slot}` nicht ab | Normtext (MSA v4.2) | ✔ Code (Doku) | `D-88`; `V2`/`V3`/`F2.4` |
| `R11-04` | – | P1 | Konsistenzschutz für Katalog und Fingerprint nur über prozesslokalen Lock-Shard je `Collection`-Objekt; FCW deckt nur `PutManifest` | `engine/collection/fingerprint.rs:60-66` | ✔ Code HEAD | `D-97`, `PA-25`; `V0`/`V3` |

### 1.2 WAL, Durability, Recovery

| ID | Alias | Schw. | Befund | Ort | Stand | Lösung |
| --- | --- | --- | --- | --- | --- | --- |
| `A1` | `SV-07` | P1 | Beschädigter letzter Frame gilt pauschal als Torn Tail, nur `warn!`; ein quittierter Commit kann still verloren gehen | `store/wal/v4.rs:98-114` | ✔ Code HEAD | `D-81`, `D-96`; `V3` |
| `A2` | `SV-07` | P2 | `has_later_frame` prüft „größere Sequenz“, nicht „lückenlos anschließend“ (`D-56`) | `wal/v4.rs:~25-32` | ✔ Code `c1bde28` | `D-81` (`I-WAL-1`); `V3` |
| `A3` | – | P3 | Byte-Scan ab jedem Offset mit CRC je Kandidat; teuer bei präparierten Dateien | `wal/v4.rs:~25` | ✔ Code `c1bde28` | `D-81` (Sync-Marke); `V3` |
| `A4` | `Audit F-15` | P1 | V4-Replay liest die ganze WAL-Datei in einen `Vec` (RAM ∝ Segment, OOM-Kandidat) | `store/wal/io.rs:60-90` | ✔ Code HEAD | `D-81` (Streaming-Replay); `V3` |
| `A5` | – | P2 | Kein Reparaturpfad für Mid-Log-Defekt im WAL (Salvage nur für SSTables) | `store/lsm/recovery.rs`, `lsm/config.rs:71` | ✔ Code `2ac8f50` | `D-81` (Präfix-Repair); `V3` |
| `A6` | – | P2 | Im Modus `Buffered` kann nach Stromausfall „Korruption“ statt Verlust gemeldet werden | `lsm/config.rs:47-54` | ✔ Code `2ac8f50` | `D-81`, `D-96` (`RecoveredWithLoss`); `V3` |
| `A7` | `K-020` | P0 | Store öffnete nach SIGKILL in 7/12 Läufen nicht (`wal-…000.log` fehlte); `crash_kill_durability` lief später leer (Exit 0 ohne Schreiben) | Evidenz `hd-store-nextest` (30.11.) | Evidenz, am HEAD unbekannt | `PA-28`; Zeugenprotokoll `V0` |
| `A8` | – | P1 | `chaos_task_massacre` (Schlüssel fehlt in bestätigtem Commit), `fsync_timeout_triggers_clean_rollback` (Schlüssel abgebrochener Tx sichtbar) | Evidenz `hd-store-nextest` | Evidenz | `PA-28` |
| `A9` | `R11-01` | P1 | `let _ = ack.send(…)` (20 Stellen) ohne Zähler; reißt der Antwortkanal nach Schreiben/`fsync` ab, erhält der Aufrufer `Storage("WAL flusher dropped")` statt `DurabilityOutcomeUnknown` | `store/wal/flusher.rs` (u. a. `:410,421`), `store/wal/io.rs:648-650` | ✔ Code HEAD | `D-80`, `D-89`; `V0` (`T-OUT-1`), `V3` |
| `R11-02` | `AU-N02` (verwandt) | P1 | Replay lädt den ganzen WAL in die MemTable und meldet Budgetüberschreitung nur per `warn!`; ein `apply_batch`-Fehler würde im Replay erneut auftreten (Boot-Schleife) | `store/lsm/recovery.rs:440-446`; `SPEC` §6.9 (v4.2) | ✔ Code HEAD | `D-90`; `V0` (`T-APPLY-1`), `V3` |
| `R11-03` | `SV-07` (Ergänzung) | P1 | Unmanifestierte SSTables landen in `quarantine/`, die Löschkette kennt das Verzeichnis nicht; `T-DEL-1` kann rot bleiben. Gleiches droht für `wal.quarantine/` | `store/lsm/recovery.rs:512-536` | ✔ Code HEAD | `D-91`; `V0` (`T-QUAR-1`), `V3` |
| `R11-06` | – | P3 | `RecoveryPolicy` (SSTables, `Quarantine/Fail/Adopt`) und die WAL-Tail-Politik aus `D-81` tragen denselben Namen | `store/lsm/config.rs:69-79` | ✔ Code HEAD | `D-91` (`WalTailPolicy`) |
| `Audit F-02` | – | P1 | Windows: `sync_parent` liefert immer `Err`; jeder HNSW-Save vergiftet den `DurabilityState` | `vector/persistence/durable.rs:167-213` | ✔ Code (v2) | `D-84`, `PA-33`; `V4` |
| `Spez. D-08` | – | P1 | `HardlinkCloner` setzt `wal_tail_offset: None`; kein `sync_all`/`sync_dir`-Nachweis | `checkpoint/…/hardlink_cloner.rs:271` | ✔ Code `c385a95` | `PA-32`; `F1.5`/`V4` |
| `AU-F14` | – | P1 | Recovery-Benchmark misst kein WAL-Replay (`close()` flusht vorher), nur Manifest-Laden | `benchmarks/contextra-bench/benches/competitive_kv.rs` (`bench_recovery_time_1m`), `store/lsm/engine.rs:290` | ✔ Code `d997920` | Messung neu aufsetzen (Kill statt `close`); `PA-39` |
| `KA-03` | – | P1 | `SPEC` `R-10` sagt: ENOSPC ⇒ `ReadOnlyDegraded`, `erase` bleibt möglich. `ReadOnlyDegraded` ist nur als Variante definiert und wird nirgends erzeugt; `StorageFull` endet in `IoFault::NoSpace`. G3 muss SSTables, Segmente und HNSW neu schreiben und hat bei vollem Datenträger keinen Platz dafür; es gibt keine Reserve | `types/src/error.rs:507`, `store/src/io_seam/append_file.rs:67` | ✔ Code HEAD | `D-98`; `F1.4` |

### 1.3 Speicher, Budget, Start, Datenmodell

| ID | Alias | Schw. | Befund | Ort | Stand | Lösung |
| --- | --- | --- | --- | --- | --- | --- |
| `AU-N01` | – | P0 | Kein automatischer MemTable-Flush: `request_flush()` ruft nur `notify_one()`, niemand wartet darauf; im Dauerbetrieb wächst der Speicher monoton | `store/lsm/engine.rs:479`, `store/compaction/engine.rs:1072-1106`, `ops/write.rs:691-694,1166-1169` | ✔ Code `d997920` | **kein D-Eintrag**; Flush-Auslösung über `FlushBarrier` (`D-80`) und Budget (`D-55`) in `V3`/`F3.6` festzulegen; `PA-35` |
| `AU-N02` | `R11-02` | P1 | Budget nicht bindend: `consume_memory` scheitert, `memtable.put` läuft trotzdem; HNSW-Arena außerhalb des Budgets | `store/…/commit.rs:135-147`, `write.rs:31` | ✔ Code `d997920` | `D-90` (Reservierung vor dem Anhängen), `D-55`; `V3`, `F3.6` |
| `AU-F01` | – | P0 | Skalierungslauf 100k scheitert bei < 10 000 Dokumenten: `upsert_document` schreibt je Term die ganze `plb:`-Posting-Liste neu (≈ 25·n² Byte), zusammen mit `AU-N01` | `text/inverted/index_struct.rs:334,393-404`, `store/memtable.rs:237-274` | ✔ Code + Modell `d997920` | `D-69` (Text-Segmente, `plb:` entfällt); `V4`; Gegenprobe `PA-36` |
| `AU-N03` | `A-15` | P1 | Schreibverstärkung je Dokument: Embedding als JSON im `user_key` (≈ 4 KB statt 1 536 B bei 384 d), Text doppelt, eine Tx je Einfügung | `engine/collection/mod.rs:81-101`, `crud/insert.rs:337-364` | ✔ Code `ad9f3cd99` | `D-69`, `D-74`; `V3`/`V4` |
| `A-13` | `SV-04`, `D6` | P1 | `load_index` lädt die ganze Collection per `scan_prefix` in einen `Vec`, parst JSON, baut HNSW neu; `Err(_) => continue` überspringt still, `DocId::from_key(..)?` bricht dagegen ab | `engine/collection/mod.rs:579-609` (`:593,601`) | ✔ Code HEAD | `D-69`, `D-70`; `V4` (Start ohne Neuaufbau) |
| `A-14` | `D6`, `K-036` | P2 | HNSW-Persistenz (`save`/`load_mmap`, ≈ 2 400 Zeilen) ohne Produktionsaufrufer | `vector/hnsw/types.rs:600-604,795-801,1190-1212` | ✔ Code `ad9f3cd99` | `D-70`; `V4` |
| `C1` | – | P2 | `collect_sorted` hält alle 16 Shard-Guards über die gesamte MemTable (`next_batch` ist inzwischen begrenzt) | `store/memtable.rs:510` | ✔ Code HEAD | `D-85` Nr. 5; `F1.4` |

### 1.4 Observer und Panic-Isolation

| ID | Alias | Schw. | Befund | Ort | Stand | Lösung |
| --- | --- | --- | --- | --- | --- | --- |
| `B1` | – | P1 | `catch_unwind`-Isolation wirkt nur bei `panic = "unwind"`; `release-dist`/`release-abort` setzen `panic = "abort"` | `store/lsm/observer.rs:146`, `Cargo.toml:165,170` | ✔ Code HEAD | `D-82`; `V3` (Observer gelöscht) |
| `B2` | `BX-04…08` (Teil) | P1 | Synchrones `recv_timeout` (1 ms) im Commit-Pfad, `entries.to_vec()` je Observer und Commit; Evidenz Close 1,32 s, Einbruch 3,1 s | `observer.rs:17,400,426` | ✔ Code `c1bde28` | `D-82`; `V3` |
| `B3` | – | P1 | `AsyncObserverAdapter` ignoriert `try_send`-Fehler und sendet leere Batches | `observer.rs:227-236` | ✔ Code `c1bde28` | `D-82`; `V3` |
| `B4` | – | P2 | Thread-Spawn per `.ok()` verschluckt, `_thread_handle` nie gejoint | `observer.rs:160` | ✔ Code `c1bde28` | `D-82`; `V3` |
| `B5` | – | P3 | `catch_unwind` im Compute-Pool schluckt Job-Panics; Kommentar mit `// SAFETY:` ohne `unsafe` | `vector/compute_pool.rs:72-90` | ✔ Code HEAD | `D-85` Nr. 5; `F1.1` |

### 1.5 Nebenläufigkeit und Latenz

| ID | Alias | Schw. | Befund | Ort | Stand | Lösung |
| --- | --- | --- | --- | --- | --- | --- |
| `BX-03` | `C2` (Teil) | P0 | `wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic` in drei Läufen je 4/6–7 rot (Timeout). Kandidat: Zustand außerhalb des Flusher-Aktors (`truncate_epoch`, `prepare_batch`) | `store/tests/core/wal_truncate_ordering.rs:138`; `wal/hmac.rs:146`, `wal/io.rs:639,717` | Evidenz, Ursache Hypothese | `PA-27`; strukturell `D-80` (`V3`) |
| `C2` | `BX-04…08`, `BX-20`, `Audit F-27` | P1 | `stress__store` in drei Läufen FAIL mit 9–10 flaky Tests (`t1` grün, `par`/`t2n` rot): Wanduhr-Schwellen 10 ms…2 s bei fsync-Median 4,6–5,3 ms, p99 59 ms; fünf nextest-Timeouts; `test_compaction_stress_and_gc` 4/6 rot | Evidenz `flake_report` ×3 | Evidenz | Konsistenzanteil `D-80` (`V3`); Testanteil: zählende Asserts, `Clock`, exklusive nextest-Gruppe |
| `C3` | `Spez. P-13` | P3 | `AHashMap` und `changes_since` je Read im SSI-Zustand | `store/src/txn/ssi.rs` | ✔ Code `c385a95` | entfällt mit SSI (`D-83`); `V3` |
| `KA-05` | – | P2 | Snapshot-Höchstalter (`ReapPolicy.max_pin_age`, `max_snapshot_age` 300 s) wird nur im Lösch-Treiber durchgesetzt und dort per `let _ =` verworfen. Ohne laufenden `erase`-Job pinnt ein vergessener Halter unbegrenzt; `Arc<CollectionView>`/gemappte Dateien haben keine Frist (Windows-Unlink, `SPEC` §9.3). Kein eigener Fehler „Frist abgelaufen“ getrennt von „Stand nicht mehr vorhanden“ | `engine/src/erasure/driver.rs:483-488`, `store/src/txn/pins.rs:49,710` | ✔ Code HEAD | `D-103` (Frist 60 s, `SnapshotExpired`); `V1`, `F1.3` |

### 1.6 Retrieval, Vektor, Text, Graph

| ID | Alias | Schw. | Befund | Ort | Stand | Lösung |
| --- | --- | --- | --- | --- | --- | --- |
| `Spez. P-02` | `N-06` (v3) | P0 | `rebuild_region` senkt den Recall (50 % gelöscht: 0,436 statt 0,510); `test_partial_rebuild_node_degree_no_isolation` rot | `vector/hnsw/…`, PROGRESS.log 05.12. | Evidenz | `PA-31`; `F3.4` |
| `A-16` | – | P1 | Flat-Scan (`D-53`) existiert nicht | `vector/src` | ✔ Code `ad9f3cd99` | `D-70`; `V1` |
| `Audit F-07` | `K-004` | P1 | Hydration an drei Stellen vor der Fusion, je Dokument ein `get_at_seq`; `multi_get_at` ungenutzt | `engine/…/hybrid/query.rs:367,396,502`, `hydrate.rs:32,82` | ✔ Code `c385a95` | `F3.3`, `V1` |
| `A-21` | `Spez. P-01` | P2 | RRF-Gewichte: Werte am HEAD korrekt `(0.5, 0.325, 0.175)`, aber als zwei Konstanten (per Gleichheitstest gekoppelt) statt einer | `types/src/types/saos.rs:162`, `rank/src/fusion/types.rs:257,534` | ✔ Code HEAD (teilweise erledigt) | `D-76`, `D-77`; `V1` (`rank` → `engine`) |
| `Spez. P-12` | – | P3 | `AHashMap<String, …>` in der RRF-Fusion | `rank/fusion/rrf.rs:53,56` | ✔ Code `c385a95` | `D-39`; `V1` |
| `A-17` | – | P2 | Graph-Staging je Insert, `CsrGraph` je Collection, `contextra-graph` Pflichtabhängigkeit | `insert.rs:375-378`, `collections.rs:130-133` | ✔ Code `ad9f3cd99` | `D-73`; `V5` |
| `A-18` | – | P2 | `futures::executor::block_on` auf Store-Futures im Text-Scanner | `text/inverted/scanner.rs:78-83,135,204` | ✔ Code `ad9f3cd99` | `D-72`; `V5` |
| `A-19` | – | P1 | MCP-Ingest schreibt jeden Chunk als eigene Transaktion | `mcp/src/server_tools.rs:306` | ✔ Code `ad9f3cd99` | `D-74`; `F0.4`/`V3` |
| `A-20` | – | P3 | `insert_text_only` und `upsert_text_only` fast identisch | `insert.rs:19-99` | ✔ Code `ad9f3cd99` | `D-67`; `V3` |
| `Spez. P-03` | `AU-F07` | P1 | Hyperkanten kopieren Maps je Mutation (`Arc::make_mut` auf Nicht-COW-Maps), 56 → 690 µs; superlineares Kanten-Insert 60k→300k (×12,9) | `graph/…/hyperedge.rs:161-179`, `graph/csr/graph_write/edge_mutation.rs:13`, `csr/inner/cow.rs:342` | ✔ Code + Messung | `D-58` (Graph aus); `F3.7`; Profil `PA-40` |
| `AU-N06` | – | P1 | Synchrone Vollkompaktierung alle 1 000 Kanten im Aufruferpfad (Default `rebuild_threshold: 1000`); Benchmark misst mit 10⁷ ohne Compaction | `edge_mutation.rs:13-60`, `csr/types.rs:84`, `binary_edge_regression.rs:28` | ✔ Code `d997920` | `F3.7` |
| `AU-N07` | – | P2 | Feste 1 024 Pending-Shards; unter gehaltenem Snapshot kopiert `Arc::make_mut` den ganzen Shard je Schreibvorgang | `graph/csr/inner/cow.rs:195-199,347-357` | Hypothese | `F3.7`, `PA-40` |
| `AU-F03` | – | P1 | CSR-Compaction 100k: ≈ 645 s je Iteration; lineare Suche widerlegt, Setup im gemessenen Teil vermutet | `csr_traversal_bench.rs` | Messung, Ursache offen | Bench auf `iter_batched`; `F3.7` |
| `AU-F06` | – | P1 | Vektor-Recall-Tests laufen in TIMEOUT (Rayon-Konkurrenz plausibel) | `contextra-vector` Integrationstests | Evidenz | `F3.4` |
| `AU-F18` | – | P2 | Recall@10 = 1,0 bei allen `ef_search` (Messung ohne Aussage) | `audit_benchmarks` | Evidenz | `D-43` (repräsentative Daten); `F3.4` |
| `BX-13` | – | P1 | Random-Read 1,6× langsamer als redb (INVALID-Lauf); Schreibvergleich nicht gleichwertig (1 Tx vs. 200 Commits) | `competitive_kv.json` | Evidenz | `D-87`, `F3.2` |
| `BX-17` | – | P2 | Hybrid vs. bestes Einzelsignal, Recall-Skalierung und Reranking nie gemessen; Wirkung der RRF-Gewichte unbelegt | `summary.md` | Evidenz (Lücke) | `PA-30`; `F2.5` |
| Abschn. G | – | P2 | `StorageEngine::scan` liefert `Vec<(Vec<u8>, Vec<u8>)>` (Range-Scan 3,15× redb); `BoxFuture` je `put`/`commit`; `compute_distance` untrusted 1,44–1,59× | `ports/src/storage.rs:242` | Evidenz | `F3.2` (`S-05`), `V5`, `F3.4` |

### 1.7 Sicherheit

| ID | Alias | Schw. | Befund | Ort | Stand | Lösung |
| --- | --- | --- | --- | --- | --- | --- |
| `AU-S01` | – | P1 | Passphrase per HKDF ohne Stretching: ein Rateversuch = eine HMAC-Auswertung; Passphrase-String evtl. nicht gelöscht (Hypothese) | `crypto/src/crypto.rs:99-120` | ✔ Argon2id `6f308df9d`, `6b1c25594` | `D-63`; `F1.6` (ohne Migration, `D-92`) |
| `Spez. D-06` | – | P1 | Kein `Zeroizing` in `contextra-store`/`contextra-sys` | – | ✔ Code `c385a95` | `PA-32` |
| `AU-S03` | – | P2 | Egress-Allowlist prüft Hostnamen als String; DNS-Rebinding möglich, falls die IP nicht gepinnt wird | `infer-http/src/client/policy.rs` | Hypothese | Prüfauftrag (Rebinding-Experiment) |
| `AU-S04` | – | P2 | Egress-Audit standardmäßig aus (`NoopEgressAuditSink`) | `infer-http/src/client/tests.rs:1697` | ✔ Code `d997920` | offen, kein D-Eintrag |
| `R11-07` | `F2`, `AU-S06` | P1 | Verschluckte Fehler im Produktionscode: 192 Stellen (81 `let _` auf `must_use`, 86 `Result::ok`, 25 `Result::unwrap_or_default`), dazu `contextra-testkit` 69 | Clippy-Probelauf | ✔ Lauf HEAD | `D-93`; `V0`/`F1.1` |

### 1.8 Verifikation, Tests, CI

| ID | Alias | Schw. | Befund | Ort | Stand | Lösung |
| --- | --- | --- | --- | --- | --- | --- |
| `BX-01` | `F1`, `AU-F05` | P0 | E2E ruft `contextra ingest`, das CLI kennt nur `gui` und `mcp`; `E2E-0`/`E2E-3` deterministisch rot | `cli/src/lib.rs:38-58`, `tests/e2e/tests/e2e.rs:30,225` | ✔ Code HEAD | `F0.4` |
| `BX-02` | – | P0 | Release-Gate (0 FAIL/TIMEOUT/PARTIAL/SKIPPED/INVALID) in keinem Lauf erreicht | alle `summary.md` | Evidenz | `F4.1` |
| `BX-09` | `F3`, `AU-F16` | P0 | Seit 02.12. kein Loom-, Miri-, ASan-, TSan- oder Fuzz-Lauf. Stand 02.12.: Loom `engine`/`store`/`mvcc`/`vector` kompilieren nicht, `loom__testkit` Attrappe, Miri `store`/`sys` rot, 7 Fuzz-Manifeste nicht parsbar (inzwischen parsbar, nie gelaufen); Miri/ASan im Audit als Harness-Fehler | Evidenz `bench-20261202T011303Z-b792f7f32`, Audit-Logs 153/154 | Evidenz | `PA-29`; `SPEC` §10.1 |
| `F2` | `SV-08` | P1 | Zwei Python-Scanner mit Testcode-Heuristik, Baseline „darf nur sinken“; Cut-Scanner verdeckt ≈ 5 900 Produktionszeilen in 17 Dateien | `tools/zero_panic_analyzer.py`, `.panic-baseline.json`, `tools/bench_lib/workspace.py:~185` | ✔ Code HEAD (Dateien vorhanden) | `D-85` Nr. 3 (Scanner entfallen); `F1.1` |
| `Audit F-01` | – | P1 | CI nur `ubuntu-latest`, keine macOS-/Windows-Matrix | `.github/workflows/ci.yml` | ✔ Code `c385a95` | `D-57`; `F0.5` |
| `Audit F-17` | – | P1 | 16 `#[ignore]` ohne Gate | Code | ✔ Code `c385a95` | `D-87`; `F4.1` (Ziel 0) |
| `Audit F-20` | – | P2 | `tests/arch` prüft weder `dev-`/`build-dependencies` noch `benchmarks/` | `tests/arch/src/lib.rs` | ✔ Code `c385a95` | `D-87` |
| `Audit F-26` | – | P2 | `test_wal_rotate_and_seal_readonly_guarantee` scheitert als root (kein `euid`-Guard) | Code | ✔ Code `c385a95` | `D-87`; `F1.4` |
| `Audit F-28` | – | P2 | `deny.toml`-Fristen (tokio-Wrapper 2027-04-30, bincode „R1.3“) nicht erzwungen | `deny.toml` | ✔ Code `c385a95` | `D-87`; `F0.5` |
| `Audit F-29` | – | P2 | `mutants-guarantees.toml` verweist auf nicht existierende Dateien | `mutants-guarantees.toml` | ✔ Code `c385a95` | `D-87`; `F1.7` |
| `Audit F-18` | – | P2 | `bincode 1.3.3` als Persistenzformat in `text`, `types`, `graph` | Cargo-Manifeste | ✔ Code `c385a95` | `R-7`; `F1.5` |
| `AU-T01` | `AU-F04` | P2 | Soft-Delete-Gate (`proof_search_throughput_not_degraded_by_deletes`) methodisch nicht belastbar: verschiedene Instanzen, kollineare Vektoren, keine Wiederholung; gemessen 1,68 bzw. 2,17 gegen Schwelle 1,5 | `vector/tests/deleted_nodes_lock_contention.rs:118-200` | ✔ Code `d997920` | Testneubau (ABBA, ≥ 20 Läufe); `PA-38` |
| `AU-N05` | `AU-F02` | P1 | Release-Lauf in einem Prozess: RSS-Messung (`/proc/self/statm`) enthält fremde Tests; RSS-Wachstum im redb-Differentialtest ungeklärt | `redb_operation_sequence.rs:14,866` | ✔ Code + Hypothese | nextest je Prozess, Versionszahl statt RSS |
| `AU-F08` | – | P2 | Fuzz-Ziel `fuzz_graph_persist` nicht kompilierbar (außerhalb des Workspaces) | `contextra-graph/fuzz` | ✔ Code `d997920` | `F0.5` |
| `AU-F09` | – | P2 | Kaputter Intra-Doc-Link `ContextraError::LockConflict` | `crates/contextra/src/lib.rs:121` | ✔ Code `d997920` | Hygiene |
| `AU-F10` | – | P2 | LICENSE-Datei fehlt | Repo-Root | ✔ Code HEAD | `F4.2` |
| `AU-F11` | – | P2 | Feature `test-utils` in `contextra-store` referenziert, nicht definiert | `store/src/lsm/engine.rs:495` | ✔ Code `d997920` | Hygiene |
| `AU-F12` | – | P2 | Binary `contextra-measure` fehlt | `benchmarks/contextra-bench/src/bin/` | ✔ Code `d997920` | Hygiene |
| `AU-F17` | `AU-H02` | P2 | Gates PASS bei 0 Benchmarks; Hyperedge-Gate misst 1k→5k und erkennt Superlinearität bei 60k–300k strukturell nicht | Audit-Logs 094, 114, 119; `hyperedge_insert_scaling` | ✔ Code `d997920` | leere Benchmarks ⇒ FAIL (`D-38`); `F0.5` |
| `AU-F20` | – | P2 | Reifegrad-Angaben in `capabilities.toml` ohne Beleg | `capabilities.toml` | offen | Prüfung |
| `AU-F21` | – | P3 | Wanduhr-Test Prompt-Injection; Guard teuer (233 Ausführungen/s im Fuzzing) | `prompt_injection/tests.rs:254` | Evidenz | Hygiene |
| `AU-F22` | – | P3 | Doctests, Dateigrößen | – | teilweise | Hygiene |
| `KA-01` | – | P1 | Positivkontrolle der Lösch-Scanner ist eine Attrappe. Der Vertrag lehnt einen Nachweis mit `control_matches == 0` ab, aber `KernelStoreScanner` ruft `record_control_match()` unbedingt **vor** dem Scan auf; Kanarien-Schlüssel werden von der Treffersuche ausgenommen statt als Pflichtfund verlangt. Der HNSW-Scanner zählt die Kontrolle, sobald der Kanarien-Index Knoten hat, ohne dass `scan_index_content` den Kanarienvektor finden muss. Ein blinder Scanner erzeugt so einen gültigen Nachweis (`ErasureState::Sealed`) | `store/src/erasure/purge_lsm.rs:802-807`, `vector/src/compat/scanner.rs:57-72`, Vertrag `ports/src/scanner/session.rs:53-61` | erledigt (`f60ac3803` Store, `6a9d150c2` HNSW, `a787cebe7` Graph, `a9f346997` Text) | Kontrolle läuft je Scanner über dasselbe Treffer-Prädikat und dieselbe Scan-Routine wie der Ziel-Scan; nur ein erkannter Kanarien-/Probe-Rest zählt. Rot-Tests `blind_*_scanner_never_mints_witness` (je Crate, R-12-Gegenprobe rot). Text-Kontrolle schreibt nicht mehr in den Store. Grenze: Store-Schichten ohne Einträge prüfen nur das Prädikat, nicht die Iteration. `KA-02` bleibt offen |
| `KA-02` | – | P1 | Scanner-Abdeckung lückenhaft: SST- und Memtable-Scan vergleichen nur Schlüssel gegen `scope.keys`, nie Wertbytes; es gibt keine `WitnessLayer` für Text-Postings bzw. Textsegmente, Checkpoints und `quarantine/` (`D-91`) | `store/src/erasure/purge_lsm.rs:820-860`, `ports/src/scanner/layer.rs:12-27` | ✔ Code HEAD | `D-102` Nr. 2–4; `F1.2`, `V4` |

### 1.9 Harness und Messung

| ID | Alias | Schw. | Befund | Ort | Stand | Lösung |
| --- | --- | --- | --- | --- | --- | --- |
| `BX-15` | `BX-19` | P1 | Kein Heartbeat, kein `final`-Marker, keine Speichermessung außerhalb der Bench-Schritte; ein hart beendeter Lauf sieht „aktiv“ aus. `MemoryMax=6G` ist inzwischen vorhanden (`tools/tests/test_harness_hardening.py:114`) | `contextra_bench_all.py:2476-2480` | teilweise erledigt | `F0.5`; Abbruchursache `PA-26` |
| `BX-21` | `F4`, `Spez. M-03/M-05` | P1 | `INVALID` führt nicht zu FAIL (`competitive_kv` PARTIAL/INVALID, `crypto`/`checkpoint` DEGRADED als PASS) | `summary.md`, `telemetry.csv` | Evidenz | `D-38`; `F0.5` |
| `BX-12` | `F4` | P1 | Messqualität: Swap 85 226 Seiten, 98,9–104,1 °C; Cool-Target 75 °C weit überschritten, `--tune` wirkungslos | `telemetry.csv` (Lauf A) | Evidenz | `D-38`; `F4.1` |
| `BX-10` | `BX-11`, `F4` | P1 | `competitive_kv` in vier Läufen nie fertig: ≈ 50 000 synchrone Einzel-Commits je Iteration; redb-Mixed, Scan, Recovery fehlen | `competitive_kv.rs:253-330` | ✔ Code `c385a95` | `D-87` (Batch-Parität); `F0.5`/`F3.2` |
| `BX-14` | – | P1 | Step-Detail meldet „0 Hang/Timeout/Crash“ trotz 5 TIMEOUT-Flakes | `summary.md` vs. `flake__stress__store.json` | Evidenz | `F0.5` |
| `BX-22` | – | P2 | Lauf bei geändertem Arbeitsbaum gestartet: 11 Schritte UNGUELTIG | `summary.md` 05.12. | Evidenz | Start-Abbruch bei dirty tree; `F0.5` |
| `BX-16` | `F4` | P2 | `RLIMIT_MEMLOCK` 8 MiB: `mlock(FailClosed)` in `sys_bench` scheitert, nur INFO | `env.txt` | Evidenz | `D-87` (Sonde entfernen) |
| `AU-F13` | – | P1 | `durable_flush_file_no_meta` 1,13 µs: nur mit No-op-`fsync` erklärbar (tmpfs vermutet); alle `sys_bench`-Durability-Werte ungültig, WAL-Group-Commit-Werte prüfen | `sys/src/durability.rs:162`, `sys_bench.rs:46-75` | Hypothese (stark) | `PA-37` |
| `AU-F15` | `AU-N04` | P2 | Mutation und Coverage ohne Daten; Umgebungsfehler ENOSPC/EAGAIN in `/tmp` | Audit-Logs 106, 112, 145 | Evidenz | Harness-Tempdir auf ext4 |
| `AU-F19` | – | P2 | Rauschen und Messhygiene (Vergleich `--no-overflow-checks` offen) | – | teilweise | `D-38` |
| `AU-H01` | – | P2 | Scale-Harness verliert Fortschritt eines abgebrochenen Intervalls; `aborted_at_docs` ist der Intervallstart | `scale_100k.rs:264` | ✔ Code `d997920` | Harness |
| `AU-H03` | – | P2 | Bench-Tempdir vermutlich in `/tmp` (bei tmpfs zählen Daten zum RSS) | `create_bench_tempdir` | offen | `PA-37` |

### 1.10 Hygiene und Doku

| ID | Alias | Schw. | Befund | Ort | Stand | Lösung |
| --- | --- | --- | --- | --- | --- | --- |
| `F5` | – | P3 | Leeres Feature `encryption-at-rest` (schaltet 8 Krypto-WAL-Tests ab) | `store/Cargo.toml:22`, `Cargo.toml:120` | ✔ Code HEAD | `D-85` Nr. 4; `F1.4` |
| `F6` | – | P3 | `contextra_loom`-Pfad: sechsfach verschachtelte `unwrap_or_else` bis `loop {}`; Mock-`remove_file` still `Ok` | `store/wal/mod.rs:136-203` | ✔ Code `2ac8f50` | `D-85` Nr. 5; `V3` |
| `F7` | – | P3 | Eingebettete „REVIEW-PASS“/„zero unsafe verified“/„RESOLVED“-Kommentare | `text/src/lib.rs:358-359`, `morphology/tests.rs:246-261`, `collection/mod.rs:~577` | ✔ Code `2ac8f50` | `D-87`; `F1.1` |
| `F8` | `BX-18` | P3 | Fester Nutzerpfad `/home/freddy/…` in `tools/local-llm` und Evidenz | `tools/local-llm/contextra-dev/src/main.rs`, `systemd/ollama-vulkan.service`, `flake__stress__e2e.json` | ✔ Code HEAD | `D-87`; `F0.5`/`F2.5` |
| `F10` | – | P3 | `io_seam`-Guard laut Evidenz rot (24 direkte fs-Aufrufe, Limit 20); Zählweise strittig | `store/io_seam` | Evidenz | offen, eigene Zählung nötig |
| `Audit F-30` | – | P2 | `io_seam.rs:122-125`: `n > data.len()` endet per `unwrap_or_default` als Erfolg | `store/src/io_seam.rs:122-125` | ✔ Code `c385a95` | `D-85` Nr. 5; `F1.4` |
| `Audit F-31` | – | P2 | Atomic-Write-Protokoll dreifach (vector, sys, Vfs-Port) | – | übernommen | `D-27`, `D-84`; `V4` |
| `Audit F-14` | – | P2 | Collection-Namensregel doppelt, abweichend in Erasure und MCP | `engine/…/collections.rs:93,212` | ✔ Code `c385a95` | `D-87` (`CollectionName`); `F1.3`/`F3.1` |
| `Audit F-21` | – | P3 | `contextra-infer-ollama` noch erwähnt in `mcp/API.md`, `engine/API.md`, `types/API.md` | Crate-Doku | ✔ Code `c385a95` | Hygiene |
| `KA-04` | – | P2 | Die Garantiegrenze der Löschung ist nur per Verweis auf „`AGENTS.md` Regel 8“ normiert (`SPEC` §1 P4, §8.5, §8.10 Nr. 7; Register `D-01`, `D-34`, `D-42`, `D-64`). Die Datei existiert nicht mehr, der Regeltext steht nirgends im Repo; kein Gate prüft Überversprechen in README, MCP- und CLI-Texten | `docs/SPEC.md:52,331,383`, `docs/ENTSCHEIDUNGEN.md:147,226,273,379` | ✔ Code HEAD | `D-101` (`SPEC` §5.5); Verweise ersetzt; Gate `F0.5`, `stage` `F1.2` |

---

### 1.11 Store-Produktionsreife V4 (`ST-xx`)

[L] = durch Lauf belegt, [C] = nur aus dem Code abgeleitet.

| ID | Alias | Schw. | Befund | Ort | Stand | Lösung |
| --- | --- | --- | --- | --- | --- | --- |
| `ST-00a` | – | P0 | [L] `reap_expired_now` vergleicht Unix-Zeit mit monotonen Registrierungsstempeln; jeder Snapshot verfällt beim ersten Reap. Folgen: `read_path_audit` rot, `flush_preserves_pinned_snapshot` flackert | `txn/pins.rs:724` | ✔ Code (Test `st00_snapshot_lives_until_max_pin_age`, rot vor Fix) | `monotonic_nanos()` |
| `ST-00b` | – | P0 | [C] Außerhalb von `pins.rs` ruft kein Lesepfad `check_valid()`/`is_revoked()`; ein verfallener Leser erhält `Ok(None)` statt `SnapshotExpired` (`D-103`) | Lesepfade `lsm/` | erledigt (`11e32f3c8`) | `history_floor` je SSTable (nur im Speicher): Flush, Compaction und Purge setzen ihn nur, wenn wirklich eine Version verworfen wurde; `get_at_seq`, `multi_get_at` und Scans liefern darunter `SnapshotExpired`. Test `st00b_read_below_flush_horizon_is_snapshot_expired`. Rest: ungepinnte Engine-CRUD-Reads (`snapshot_seq()` ohne Pin) können bei Überschreiben und Flush dazwischen `SnapshotExpired` statt Retry bekommen → ST-38 |
| `ST-01` | – | P0 | [C] Replay-Flush schrieb SSTables ohne Checkpoint; `sst_hwm` hob `min_expected_seq` über das nicht gekürzte WAL, das nächste Öffnen scheiterte dauerhaft mit `WalCorruption` | `lsm/recovery.rs` | erledigt (S1) | Frames ≤ `sst_hwm` laufen durch Applier, aber nicht erneut in die MemTable; Test `st01_replay_flush_reopen_idempotent`. Vereinheitlichung des Flush-Pfads bleibt S4 (C) |
| `ST-06` | – | P0 | [C] `flush`/`maybe_compact`/`FlushBarrier` liefen nach Poison weiter und änderten die Platte | `lsm/ops/compaction.rs`, `lsm/flush.rs`, `lsm/actor.rs` | erledigt (S1) | `ensure_unpoisoned` vor und nach der Flush-Sperre; Test `st06_poison_blocks_flush` |
| `ST-02` | – | P0 | [L lt. Auftrag] Vektoren nach `close()` verloren: `vis_table`, `.vseg`, `.tseg`, HNSW werden geschrieben, nie gelesen; `CommitApplier` ohne Wiederherstellungsweg | `CommitApplier`, `lsm/ops/compaction.rs` | offen | S5 (Zielentwurf D); Rot-Test entsteht mit dem `restore`-Port |
| `ST-03` | – | P1 | [C] Aufrufer liefert `manifest_bytes` vor der Slot-Vergabe; `CommitOutcome` gibt keine Slots zurück | `contextra-ports/commit_applier.rs` | teilweise `2f0bb3136`: `CommitReceipt {seq, slots}`; offen: Manifest mit Slots erst nach Vergabe (Zweischritt oder Aktor-Patch), kein Zielentwurf A im Repo | S3 (Zielentwurf A) |
| `ST-04` | – | P0 | [L] Zwei `PutManifest` desselben `doc_key` in einem Batch und rohes `KvPut` auf Manifest-, Katalog-, Record-, `:fp`-, `:gen`-Schlüssel werden `Committed` | `lsm/actor.rs` `admit_request` | erledigt (S2) | `CatalogTxn`: Dokument nur einmal je Batch, Systemschlüssel nur typisiert über `KvPut`/`KvDelete`; Tests `st04_*` grün |
| `ST-05` | – | P1 | [C] `absorb_recovered_kv` verwirft nicht dekodierbare Systemwerte still; live zählt der Aktor, beim Replay gilt die Version aus den Bytes | `lsm/recovery.rs` | erledigt (S2) | `absorb_recovered_kv` gelöscht; Aktor und Replay mutieren über dieselbe `CatalogState::apply`, Version = letzte+1, Fehler im Replay → `WalApplyFailed`; Property-Test `s2_live_state_equals_replay_state` |
| `ST-07` | – | P0 | [L] Zweites `Retire` desselben Slots wird `Committed` | `lsm/actor.rs` `admit_request` | erledigt (S2) | `CatalogState.retired`, `:gen`-Wechsel leert die Menge; Test `st07_double_retire_rejected` grün |
| `ST-08` | – | P0 | [L] Vektor ohne gebundenen Fingerprint wird `Committed`; `NaN`/`Inf` werden nicht geprüft | `lsm/actor.rs` `admit_request` | erledigt (S2) | `validate_vector` in der Zulassung: Fingerprint gebunden, Dimension, endliche Werte; Test `st08_vector_without_fingerprint_rejected` |
| `ST-09` | – | P0 | [L] `new_next_slot` aus `CompactCutover` fehlt im WAL; nach Reopen vergibt die neue Generation wieder Slot 0 | `lsm/actor.rs` | erledigt (S2) | `:gen`-Wert = `gen_le64 ‖ next_slot_le32` im WAL, `store_format` 6; Test `st09_cutover_next_slot_survives_reopen` grün |
| `ST-10` | – | P1 | [C] `record_key` ohne `GenerationId` (auch SPEC §5.1) | `record.rs` | erledigt (S3, `D-105`): `…:g:{gen}:r:…`, Test `st10_record_key_separates_generations` | S3 (Zielentwurf G), `store_format` 6 |
| `ST-11` | – | P0 | [C] `submit_commit` umgeht das Erasure-Gate | `lsm/engine.rs`, `lsm/ops/write.rs` | erledigt (S3, `D-105`): Gate in `admit_request` über `wal_op_key`, Test `st11_submit_commit_respects_erasure_gate` | S3 |
| `ST-12` | – | P1 | [C] `gated_slots` immer leer (`D-99`) | `lsm/ops/compaction.rs` | offen | S4 |
| `ST-13` | – | P0 | [L lt. Auftrag] Segmentliste im Manifest wird je Flush ersetzt; bei zwei Collections bleibt nur der HNSW der zweiten referenziert | `lsm/ops/compaction.rs`, `manifest/state.rs` | ✔ Code `ea7ed298f` (Flag 2 = Liste, ohne Bump) | S4; Rot-Test mit Sichten aus S5 (heute schreibt nur ein Applier mit Sichten HNSW) |
| `ST-14` | – | P1 | [L] Alte Artefakte (`actor_state`, `time_index`, …) werden nie gelöscht: 3 Dateien nach 3 Flushes | `lsm/ops/compaction.rs` | erledigt (`28ea81f29`, Testkit `e6445b0fd`) | Tests `st14_old_artifacts_removed_after_flush`, `st14_crash_during_flush_cleanup_keeps_data` (CrashVfs, Gegenprobe rot) |
| `ST-15` | – | P1 | [C] WAL umgeht das konfigurierte VFS; Uhr und RNG fest verdrahtet | `lsm/actor.rs`, `wal/mfw5.rs`, `lsm/recovery.rs` | erledigt (S3): `LsmConfig::env: StoreEnv` (io, clock, rng); WAL-Leser/-Writer, Snapshot-Registry, TxBuffer und Compaction im Öffnungspfad nutzen sie; `fsync.rs` gelöscht. Test `st15_wal_goes_through_configured_vfs`, Gate `st15_store_umgebung_nur_injiziert`. Offen: `LsmStorage::set_clock` (Parallel-API, fällt mit dem Observer-Rückbau) | S3 (`StoreEnv`) |
| `ST-16` | – | P2 | [C] `ReadOnlyDegraded` wird nie zurückgesetzt | SPEC §9.1 | offen | S4 |
| `ST-17` | – | P1 | [L] Nach Reopen und Flush bleiben alte WAL-Segmente liegen (5 vorher, 4 nachher) | `lsm/recovery.rs` | erledigt (`a5c3bbdd8`) | Test `st17_old_wal_segments_removed_after_reopen_flush` (Rest gezielt angelegt, da Auto-Flush seit ST-18 sonst vorher abräumt); Crash-Abdeckung über `st14_crash_during_flush_cleanup_keeps_data` |
| `ST-18` | `AU-N01` | P1 | [L] Kein automatischer Flush: 400 KiB bei Limit 64 KiB, 0 SSTs nach 2 s | `lsm/engine.rs` | erledigt (`43250a89e` FlushCtx, `ecff1fd0c` Flush-Schleife) | Tests `st18_auto_flush_after_memtable_limit`, `st18_auto_flush_coalesces_and_close_cancels_loop`; 10× wiederholt grün. Loom nicht anwendbar (tokio `Notify`/`CancellationToken` nicht unter Loom-Fassade) |
| `ST-19` | – | P2 | [C] `next_slots` je Anfrage geklont, lineare Collection-Suche, `FlushBarrier` klont alle Manifest-Versionen | `lsm/actor.rs` | teilweise (S2) | Kein Klonen je Anfrage, Map- statt Linearsuche (`CatalogState`); offen: Snapshot-Kodierung je Flush (S7) |
| `ST-20` | – | P2 | [C] WAL-Datei je Group-Commit neu geöffnet | `lsm/actor.rs` | offen | S7 |
| `ST-21` | – | P2 | [C] Falsche Poison-Ursache `HmacChainDiverged` | `lsm/actor.rs` | erledigt (S2) | Neue Ursache `PoisonCauseKind::ApplyInvariantViolated` (am Enum-Ende), Kodierung vollständig inkl. `TornWrite`; Test `st21_applier_violation_poisons_with_own_cause` |
| `ST-22` | – | P2 | [C] `lsm/actor.rs` ~2 000 Zeilen, fünf Verantwortungen | `lsm/actor.rs` | offen | S7 (Zielentwurf H) |
| `ST-23` | – | P2 | [C] Nicht eingebundene Testdateien, `wal_spec_pending.rs`, veraltete Doku (HMAC, `commit_mutex`), Rest `wal_flusher_window_micros` | `tests/`, `lib.rs`, `lsm/mod.rs` | offen | S7 |
| `ST-24` | – | P2 | [C] SPEC `CollectionId` gegen Code `CatalogColId`; Lock-Rang 970 fehlt in R-5; V0-Testtabelle im Register leer | SPEC, Register | offen | S7 |
| `ST-27` | – | P2 | [C] `admit_request` ändert `catalog`/`fingerprints`/`next_slots`/`manifest_versions` vor dem dauerhaften Schreiben; scheitert der Schreibvorgang danach, bleibt der RAM-Zustand vorgerückt (heute durch Poison entschärft, aber kein sauberer Zustandsautomat) | `lsm/actor.rs` `admit_request` | erledigt (S2) | Zulassung in `CatalogTxn` mit Undo-Log; Ablehnung rollt vollständig zurück (`failed_batch_rolls_back_everything`), Schreibfehler danach vergiftet den Store |
| `ST-25` | – | P0 | [C] SIGKILL zwischen Anlegen eines neuen WAL-Segments und erstem Schreiben hinterließ eine 0-Byte-Datei; `open` scheiterte dauerhaft (`empty WAL segment without MFW5 header`), gefunden durch `crash_kill_durability` | `lsm/recovery.rs` | erledigt (S1) | Letztes Segment kürzer als der Header wird dauerhaft entfernt (nie bestätigt); Test `st25_empty_tail_segment_after_crash_opens` |
| `ST-26` | – | P1 | [B] Workspace-Clippy schon am HEAD rot: `contextra-engine` (`allow(clippy::unreachable)` gegen `-F`, ~100 Stellen) und `contextra-bench` (`Result::ok`, D-93) | `contextra-engine`, `benchmarks/` | erledigt (W0, `fcbe09f67`) | Ursache waren Makros: `#[tracing::instrument]` auf `async fn` und `#[tokio::main]` erzeugen intern `allow(clippy::unreachable/expect_used)`. 99 `trace`-Spans entfernt, Bench-`main` mit expliziter Runtime, CLI-Parser des Bench gibt bei ungültigem Wert einen Fehler statt den Default |
| `ST-28` | – | P0 | [L] Engine schreibt noch `__tx_intent:`-Schlüssel; der Store-Replay verweigert sie seit `D-92` → `delete_document_removes_every_chunk_across_restart` scheitert beim Reopen mit `UnsupportedStoreVersion` (schon vor S2 rot) | `contextra-engine/src/collection/mod.rs` `namespaced_key` | erledigt (S3) | Intent-Protokoll (`intent.rs`, `cleanup.rs`, `recover_pending_intents`, `repair_on_open`, Schlüsseltyp 3) entfernt; `commit_internal` macht genau einen Store-Commit (Dokumente, Postings, Text-Statistik), danach HNSW und Graph im Speicher; `repair` trägt fehlende Vektoren jetzt wirklich nach (vorher toter `fallback_any`-Zweig) |
| `ST-29` | – | P1 | [B] `tests/arch` am HEAD rot: `contextra-ingest` fehlt in `RING_TABLE`/`capabilities.toml`; `CommitSeq::from_wire` in `segments.rs:522/527` außerhalb der D-94-Allowlist | `tests/arch`, `crates/contextra-ingest`, `segments.rs` | erledigt (S3) | `contextra-ingest` in `capabilities.toml` (Ring 2, Klasse A, nach Freigabe) und `RING_TABLE`; `VisTable`-Kodierung nach `src/vis_table.rs` verschoben |
| `ST-30` | – | P1 | [B] Sechs Engine-Tests (`ssi_read_path_coverage` ×3, `write_skew_via_engine_api` ×3) verlangen SSI-Tracking, das der Store nach SPEC §6.9 (`D-79`ff.) zurückgebaut hat; am HEAD schon rot | `contextra-engine/tests/ssi_read_path_coverage.rs`, `write_skew_via_engine_api.rs` | Tests erledigt (W0, `eeba8507e`): ersetzt durch `snapshot_isolation_fcw.rs` (disjunkte Schreibmengen committen beide, Write-Skew zulässig nach `D-83`); offen: Produktionspfade `get_tracked`/`supports_ssi_tracking` zurückbauen, Lost-Update siehe `ST-36` | mit dem Rückbau der Engine-SSI-Pfade (`get_tracked`, `supports_ssi_tracking`) entfernen bzw. durch Serialisierbarkeit über den Single-Writer-Aktor ersetzen |
| `ST-31` | – | P1 | [B] Test `v0_defect_classes::d7_orphan_registry_and_pending_intent_reconciled_on_reopen` am HEAD rot: Reopen meldet `UnsupportedStoreVersion("legacy __tx_intent key in SSTable")`, weil der Test noch Intents schreibt (seit ST-28 entfernt) | `crates/contextra/tests/v0_defect_classes.rs` | erledigt (W0, `2f0545b78`) | Test geteilt: `d7_orphan_registry_persisted_and_clean_reopen` und `d7_legacy_pending_intent_rejected_on_reopen` (Altbestand ⇒ `UnsupportedStoreVersion`, `D-92`) |
| `ST-32` | – | P2 | [B] Test `txid_monotonicity_and_recovery::test_crash_recovery_reconstructs_highest_txid_when_meta_missing_or_corrupt` am HEAD rot: korrupter Zähler gibt `Serialization`-Fehler, der Test erwartet eine Rekonstruktion | `crates/contextra-checkpoint/tests/txid_monotonicity_and_recovery.rs` | erledigt (W0, `e424b4d9a`) | Fail-closed bestätigt: ein korrupter Zähler kann eine vergebene TxId ohne Checkpoint verdecken; Test erwartet jetzt `Serialization` beim Öffnen, der Fall „Zähler fehlt“ rekonstruiert weiter |
| `ST-33` | – | P2 | [L] Zeitabhängiger Test `contextra-mcp` `prompt_injection::tests::test_detect_recursive_precomputed_patterns_performance` flackert: in der Workspace-Suite rot, isoliert 1 von 3 rot (1,93 s), sonst grün (~0,56 s). Ebenso `contextra-vector` `deleted_nodes_lock_contention::proof_search_throughput_not_degraded_by_deletes` (Verhältnis-Schranke 1,5 über Wandzeit, in Baseline und nach W0 unter Volllast rot) | `crates/contextra-mcp/src/prompt_injection`, `crates/contextra-vector/tests/deleted_nodes_lock_contention.rs:198` | offen | Wandzeit-Schranke im Unit-Test durch eine Bench-Schwelle oder einen Zähler (Schritte statt Zeit) ersetzen; Grenze nicht anheben |
| `ST-34` | – | P2 | [C] `Collection::relate_n_ary` nimmt `predicate` entgegen, speichert es aber nicht in der Hyperkante (vorher nur im `trace`-Span erfasst) | `crates/contextra-engine/src/collection/relate.rs` | offen | Prädikat in `HyperEdge` aufnehmen oder Parameter entfernen (API-Entscheidung) |
| `ST-35` | – | P2 | [C] `load_tx_counter` verschluckt einen Fehler von `storage.last_tx_id()` per `if let Ok(..)`; bei einem Lesefehler wird die Rekonstruktion ohne diesen Wert fortgesetzt (`D-93`) | `crates/contextra-checkpoint/src/store.rs:169` | offen | Fehler mit `?` weitergeben; vorher prüfen, welche Engines `last_tx_id` nicht unterstützen |
| `ST-36` | – | **P1** | [L] **Lost Update:** Zwei überlappende Transaktionen ändern dasselbe Dokument per `update_op`; beide `commit()` liefern `Ok`, die zweite überschreibt die erste still. Ursache: Die Engine schreibt Dokumente per KV-Put statt `PutManifest` mit `expected_version`, die FCW-Prüfung im Aktor (`actor.rs:676-710`) wird nie erreicht; `update_op` liest zudem mit `u64::MAX` statt mit dem Snapshot der Transaktion. SSI war bis ST-28 der einzige Schutz | `contextra-engine/src/collection/crud/update.rs:70-77` | offen | Reproduktion: `insert(k)`, `tx1/tx2 = begin_transaction()`, beide `update_op(k)`, beide `commit()` ⇒ beide `Ok`. Korrektur mit dem Dokumentmodell (`D-49`, Welle 2): Engine-Schreibpfad auf `PutManifest`+FCW; Test `fcw_same_document_second_committer_loses` entsteht dann rot-zuerst |
| `ST-37` | – | P1? | [C] Purge schreibt `FusedFlush` mit `artifacts: Default::default()`; `ManifestState` übernimmt das als `latest_artifacts`, ein Reopen nach Purge lädt also weder `actor_state` noch `time_index` (Katalog- und Zeitindex-Zustand nur noch aus WAL-Replay ab dem Checkpoint). Ungeprüft, ob dabei Zustand verloren geht | `erasure/purge_lsm.rs:537`, `manifest/state.rs:110` | offen | Rot-Test: Collection anlegen, flush, purge, reopen ⇒ Katalog prüfen; Korrektur: Purge übernimmt die aktuellen Artefakte oder schreibt eigene |
- `SB-20` (neu, 2026-12-10, P1): `D-98` Nr. 1/4 ist als „✔ Code“ markiert, die Datei `RESERVE` existiert aber nicht (kein Anlegen beim `open`, kein Kürzen/Auffüllen beim G3-Neuschreiben, keine `Health.erase_reserve`). Heute prüft der Purge nur `available_space ≥ Kopie + reserve_bytes` und meldet sonst `InsufficientSpace` (fail-closed, nie `Sealed`); bei tatsächlich vollem Datenträger bleibt `erase` damit in `Pending { blocker: NoSpace }` statt die Reserve zu nutzen (`R-10`-Zusage nicht erfüllt). Nutzen: `erase` bei ENOSPC; Risiko: neue Datei im Datenverzeichnis, 128 MiB Nullbytes je Store (Tests brauchen kleinere Konfiguration, `lsm_open_close`-Bench). Arbeitspaket: `F1.4` (Store, nach WPS-06).
- `SB-21` (neu, 2026-12-10, P1): `crates/contextra` (Fassade) kompiliert nicht gegen die umgebaute Engine (`contextra_engine::{Contextra, ContextraConfig, EraseOptions, …}` entfernt); damit laufen `deletion_e2e` und alle Fassadentests nicht (Fertig-Kriterium WPS-06 „`deletion_e2e` 3× stabil“ blockiert). Zusätzlich scheitert `cargo check --workspace` an `SysFsClass::Tmpfs` (`crates/contextra-store/src/lsm/recovery.rs:32`) bei Feature-Vereinigung. Arbeitspaket: Fassade `F0.2` bzw. Engine-Schritte; `Tmpfs` mit `contextra-sys`.
- `SB-22` (neu, 2026-12-10, P1): SST in verschlüsselten Stores verschlüsselt nur Datenblöcke; Index-Block (`last_key` je Block), Metadaten (`first_key`/`last_key`) und Bloom-Daten liegen im Klartext (`sstable/builder.rs:226-487`, `:649`). Schlüssel enthalten u. a. Collection-Namen (nachgewiesen in `t_enc_1_…`, dort als Ausnahme markiert). Nutzen: vollständige Verschlüsselung at rest (SPEC §5.5 Nr. 4). Risiko: SST-Formatänderung (Rückfrage nach CLAUDE.md, `store_format`). Arbeitspaket: `F1.6` (Store, nach WPS-09).
- `VEC-F01` (2026-12-10, P0, VEC-WP-00 erledigt): 50 von 55 Testdateien in `crates/contextra-vector/tests/` lagen hinter `#![cfg(feature = "ports-compat")]`; das Feature ist seit Schritt 6 (`D-132`) entfernt, die Dateien übersetzten still zu nichts. Triage: 14 kompilieren gegen die heutige API und laufen grün (jetzt Module in `tests/integration.rs`). 38 nutzten nur die gelöschte Port-API (`insert/commit/search` über `contextra_ports::VectorIndex`, `TxId`, `VectorCandidateStream`, `HnswErasure`, `search_at`, `rollback`) und sind gelöscht (Kategorie c; wiederherstellbar über den Lösch-Commit `git show <commit>^:crates/contextra-vector/tests/<datei>`). Neu zu schreiben gegen `VectorIndex`: `deletion_zeroize_test`, `reconstruction_attack_test`, `deletion_ghost_pointer_proptest` → WP-31; `recall`, `recall_vs_brute_force`, `filtered_selectivity_recall`, `sq8_rerank_recall`, `adaptive_ef_recall` → WP-50; `determinism_test`, `hnsw_seed_determinism`, `hnsw_layer_determinism`, `differential_testing`, `acorn_hnsw_differential` → WP-52; `persistence_mutation_matrix_test`, `mmap_toctou_test`, `mmap_neighbor_validation` → WP-41/42; `loom_quantizer_race_test`, `deleted_nodes_lock_contention`, `poisoning` → WP-12/14. Ersatzlos (entfernte Pfade): `vector_candidate_stream`, `hnsw_scanner_purge_test`, `header_v4_migration_test`, `rollback`, `campaign_*`, `k02_snapshot_rebuild_determinism`. Ebenso am HEAD nicht übersetzbar und gelöscht: Benches `audit_benchmarks`, `contention_bench`, `hnsw_delete_search_bench`, `overfetch_selectivity` (alte Port-API; Neufassung `E-V1…E-V3` in WP-51); `hnsw_bench` und Beispiel `standalone_vector` neu gegen `VectorIndex`. Gate: `tests/registration_gate.rs` (jede Datei registriert, keine dateiweiten Feature-Gates), Rot-Probe belegt.
- `VEC-F09` (2026-12-10, P1, Teil VEC-WP-01 erledigt): Clippy-Teil bestätigt und behoben (keine `#[allow]` mehr im Produktionscode, `SystemClock` mit `SystemTime::now` entfernt, Gate `vec_wp01_kein_allow_im_produktionscode` in `tests/arch`). Engine-Teil veraltet: `crates/contextra-engine/src` referenziert `contextra_vector` nicht mehr. Offen für WP-11: `src/hnsw/vector_index_impl.rs` (alter async-Pfad `insert_core`/`search_core`/`commit_core`/`delete_core`/`len_core`/`is_rebuild_required_core`) und `HnswIndex::search_filtered_internal` sind nur noch `#[cfg(test)]` und werden allein von `src/hnsw/tests.rs` genutzt; mit dem Umschreiben dieser Tests auf `VectorIndex` entfernen. VEC-WP-10 erledigt (2026-12-10): Port-Typen aus `contextra_ports`, `ChunkSlot` statt `DocId`, dichte `SlotTable` statt `doc_to_node`-Map.
- `VEC-F14` (2026-12-12, widerlegt): Verdacht, `RECALL_EF_FLOOR = 800` kaschiere ein Graphqualitätsproblem. `hnswlib` erreicht auf identischen Daten (128 d gleichverteilt, 22k/30k, M=16, `ef_construction`=200) dieselben Werte wie unser Graph (30k: `ef`=200 0,769 gegen 0,770; `ef`=800 0,978 gegen 0,981), die Schwäche liegt also an den Daten. Gleichverteilte Zufallsvektoren sind nach `D-43` Diagnose, nie Gate. Auf der `D-43`-Fixture (geclustert-normiert 10k×128) Recall@10 = 1,0 bei `ef`=64. Offen: Höhe des Floors erst mit echter Embedding-Fixture (Rückfrage E-4) entscheiden; das Gate `recall_30k_random_at_recommended_ef` nutzt Zufallsdaten und widerspricht `D-43`, es bleibt bis dahin bestehen. Belege: `evidence/2026-12-12-hnsw-recall/`.
- `VEC-F15` (2026-12-12, P1, erledigt): `VectorReader::search` rechnete im HNSW-Anteil mit `max(ef, k)` statt `max(ef, 2·k)` (`D-43` (5)). Zuerst rot: `ef_below_two_k_is_raised_to_two_k`; Gate `d43_recall_clustered_10k_ef64` ergänzt (Rot-Probe `m=1`: Recall 0,015).
- `REPO-01` (neu, 2026-12-12, P1): `target-vec/` ist versioniert und gepusht (11 437 Build-Artefakte aus „Shell-Commit“ `94be087b5`/`5d3ee79be`; unter `target*` insgesamt 13 880 Dateien). `.gitignore` deckt nur `target/`, `tools/check_git_hygiene.sh` ließ es durch. Jeder Lauf mit `CARGO_TARGET_DIR=target-vec` verändert den Arbeitsbaum. Korrektur: `git rm -r --cached`, `.gitignore` um `target-*/` ergänzen, Hygiene-Gate erweitern (Rückfrage, weil großer Index-Umbau; die Historie bliebe aufgebläht).
- `VEC-F13` (neu, 2026-12-10, P3, Werkzeug): Der Zero-Panic-Lauf mit `-F clippy::disallowed_methods` ist pro Crate nicht nutzbar, weil Clippy `-F` auch auf Workspace-Pfadabhängigkeiten anwendet und dort berechtigte `#[allow]`/`#[expect]` (`contextra-simd/src/dispatch.rs:224`, `contextra-types/src/narrow.rs:11`) mit E0453 abbricht. Für Einzel-Crate-Gates `-D` plus Arch-Gate „kein `allow`“ verwenden (Muster `check_kein_allow` in `tests/arch`). Arbeitspaket: Gate-Doku `tools/README.md` bei nächster Berührung.

## 2. Erledigt, widerlegt, zurückgenommen

| ID | Befund | Ergebnis | Beleg |
| --- | --- | --- | --- |
| `U-02` (`C4`, `Audit F-19`) | SSI-Register wächst bis fail-closed | erledigt (`D-78`); SSI entfällt in `V3` (`D-83`) | ✔ Lauf `m7_full_register_does_not_reject_disjoint_transactions` am `55e121e26`; `cargo test -p contextra-store --test txn` 74/74, 0 ignoriert am HEAD |
| `A10` | Testorakel erwartet Sequenzen 1, 3 nach Rollback | Orakel korrigiert auf 1, 2 (`I-WAL-1`) | `store/tests/fault/wal_flusher_rollback.rs:61-87` (`D-81` Befund 3) |
| `Audit F-22` | `[profile.bench]` ohne `overflow-checks` | erledigt: `inherits = "release"` | `Cargo.toml` `[profile.bench]` am HEAD |
| `Audit F-03` | `verify.sh` meldet `COMPLETE` ohne Pflicht-Gates | gegenstandslos: `scripts/verify.sh` existiert nicht mehr | HEAD |
| `F9`, `Audit F-24` | `KNOWLEDGE.md` veraltet | gegenstandslos: Datei existiert nicht mehr | HEAD |
| `Audit F-04` | BM25-Fallback las mit `u64::MAX` | behoben; Rest Adapter `wand.rs:674,814` prüfen | `text/…/wand.rs:297,346` (`c385a95`) |
| `Audit F-05` | `decode_compact(..).ok()` verschluckt Korruption | behoben | `wand.rs:346` |
| `Audit F-06`, `Spez. P-07` | `take_while(b != b'0')` kappt Namespace | behoben (`K-003`) | `wand.rs:304-312` |
| `Audit F-09` | `truncate(k*3)` vor Supersedes-Filter | behoben | `query.rs:589` |
| `Audit F-10` | `delete_document` verschluckt defekten Vorwärtsindex | behoben | `index_struct.rs:524-530` |
| `Audit F-11` (Teil) | Defektes Dokument ergibt `Ok(None)` | behoben in `crud/read.rs:46-58`; `hydrate.rs` ungeprüft | `c385a95` |
| `Audit F-08` (Teil) | `get_links` las `u64::MAX` | behoben (`get_links_at`) | `links.rs:279-301` |
| `Audit F-13`, `Audit F-21` (Teil) | `contextra-db`, `contextra-infer-onnx`, `volatile_vault.rs` u. a. | entfernt | HEAD |
| `Spez. G-01` | `fmt`, Clippy | grün (Stand 06.12.) | Lauf A/B |
| `Spez. B-01`, `B-03` | `diskann`, Build-Blocker | entfernt | Lauf A/B |
| `Spez. P-09` | MCP-Stdio-Tests | grün (167/167, Lauf A) | `mcp_test.rs:959` |
| `Spez. P-14` | Bloom mit BLAKE3 | XXH3-128 ab Format 5 (`D-41`) | laut Spezifikation |
| 05.12. `chaos_power_cut` | Binary nicht gefunden | in Lauf A/B 6/6 grün | Evidenz |
| `K-013`, `Spez. P-16`, `B3` (alt) | Schreibsperre im Suchpfad | nur hinter nicht aktiviertem Feature `partial-index-rebuild`; kein Default-Befund | `vector/Cargo.toml:48` |
| `D2` (alt, `block_next_sync`) | Fault-API ohne `cfg` | zurückgenommen: `pub mod fault` ist gegated | `wal/mod.rs:5-6` |
| `AU-F03` (Hypothese) | lineare Suche in `tombstoned_edges` | widerlegt (`HashSet`, O(1)) | `csr/inner/mod.rs:48` |
| `AU-S02`, `AU-S05` | Nonce-/AEAD-Design; MCP ohne Listener, Schreiben opt-in | positiv, kein Befund | `crypto.rs`; `cli/src/lib.rs:78`, `mcp.rs:173` |
| Panic-Fläche, Unsafe, Lock über `.await` | – | 0 Produktions-Treffer (Stand `2ac8f50`); `-F`-Gate seit `D-85` | Schwachstellen-Inventar §4 |

---

## 3. Lauf-Historie der Evidenz

| Lauf | Commit | Dauer | Ausgang |
| --- | --- | --- | --- |
| 28.11. | `ff2c2a41c` | 792 min | vollständig; 8 FAIL, 1 TIMEOUT; `harness_scale__100000` rc = −9 nach 5 671 s bei 12 292 MiB Swap |
| 01.12. | `868a64362` | 433 min | Strg-C; 103 abgebrochen |
| 02.12. | `b792f7f32` | 372 min | **letzter vollständiger Lauf**, einziger mit Deep-Stufe; 31 FAIL, 1 TIMEOUT, 2 PARTIAL, 8 SKIPPED |
| 05.12. morgens | `dbfc0e6d8` | 249 min | Strg-C; 11 UNGUELTIG (`BX-22`) |
| 05.12. abends (A) | `492100b77` | 286 min | endet ohne Abbruchgrund; 80 PENDING |
| 06.12. (B) | `492100b77` | 47 min | endet ohne Abbruchgrund; 104 PENDING |
| 07.12. Audit | `357fd4207` | – | Profil `standard`, `--jobs 1`; Quelle der `AU-`-Befunde |

Abbruchursache von A und B (OOM, Suspend, Strom): `PA-26`.

## 4. Nicht geprüft (Wissenslücken, keine Befunde)

Audit F-16 (Qualität der `SAFETY`-Kommentare), F-25, F-32; Spez. D-01…D-05, D-07, D-09, P-05, P-06, P-08, P-10, P-11, P-15, P-17, P-18, M-02, M-04, M-06, M-08, V-03, V-05…V-07; Standardwert von `encryption_passphrase`; Snapshot-Verhalten von `CowPendingEdges` (`AU-N07`); Wirksamkeit des Prompt-Injection-Guards; MCP-Injection-Guard-Reihenfolge; vollständige Slice-Indexierung (nur Lint `indexing_slicing`).

- `ST-38` (neu, P2): Engine-CRUD-Lesepfade (`Collection::get`/`scan`/`multi_get`) holen `snapshot_seq()` ohne Pin. Seit ST-00b führt ein Überschreiben samt Flush zwischen Seq-Holen und Lesen zu `SnapshotExpired` statt zu stillen Falschdaten. Nutzen: pin-first wie `CheckpointPinGuard::new_at_latest` oder einmaliger Retry mit frischer Seq. Risiko gering, berührt `engine/collection`.
- `AU-S02` (neu, P2): Passphrase liegt als `String` in `LsmConfig` (`store/src/lsm/config.rs:32`), Engine-Config (`engine/src/lib.rs:204`) und Builder; beim Drop nicht gelöscht, nur der abgeleitete Schlüssel ist `Zeroizing`. Nutzen: kein Klartext im Speicherabbild; Risiko gering (Typwechsel auf `Zeroizing<String>`).
- `DEP-01` (neu, P2): `cargo deny check advisories` rot durch RUSTSEC-2026-0649/0650/0659 in `serde_json`, schon vor AU-S01 vorhanden. Update prüfen (neue Version = Rückfrage).
- `ST-39` (neu, P1?): `differential_redb_under_memory_pressure_large_values` sporadisch rot mit `Not found: …/wal_000002.wal` nach `Restart`/`Compact` (Seed in `tests/proptest-regressions/redb_operation_sequence.txt`, Wiederholungen grün). Verdacht: Zeitfenster zwischen WAL-Segment-Löschung (ST-17, `PendingDelete`) und Recovery/Auto-Flush. Ursache offen, `/deep` empfohlen. Nachtrag 2026-12-10: gleiches Symptom (`wal_000001.wal`) in `prop_campaign_lsm_differential_simulation` nach `CloseAndReopen` (dort `drop` + 10 ms Pause), nur im vollen nextest-Lauf, einzeln und unter CPU-Last 13× grün. Hypothese: `Drop` bricht nur ab; eine laufende `spawn_blocking`-Datei-Operation (`StoreIo`) hält keinen `StoreDirLock`-Anteil und kann nach Freigabe der Sperre noch WAL-Segmente löschen, während der neue Store öffnet.
- `FL-01` (neu, P3): `background_workers::tests::test_orphan_cleanup_rebuild_backoff_and_alert` (`engine/src/background_workers/tests.rs:354`) unter Parallellast sporadisch rot, einzeln stabil grün; zeitabhängiger Backoff.
- `SB-01`…`SB-17` (neu, 2026-12-09, `crates/contextra-store/PLAN.md` §2): Store-Spezifikationsbefunde (P0: `SB-01` kein Segmentleser, `SB-03` kein Segment-GC / O(N×Flushes); P1: `SB-02` `ST-02`-Beleglücke, `SB-04` Löschkette ohne Segmentschichten, `SB-05` `D-99` `gated_slots` leer, `SB-06` `keys.hdr` nicht angeschlossen, `SB-07` abgeleitete Dateien unverschlüsselt, `SB-08` Replay-Budget nur `warn!`, `SB-11` Altpfad lebt; P2: `SB-09` WAL-Handle je Batch, `SB-10` `inspect_wal_dir` liest voll, `SB-12` API-Fläche > 250, `SB-13` `compact` Phase B nicht persistent, `SB-14` Leistungsgates offen; P3: `SB-15` Test-Binaries R-9, `SB-16` Reste `HmacChainDiverged`/`wal-v3-hmac`, `SB-17` Doku-Drift). Umsetzung über `WPS-00`…`WPS-14`.
- `SB-18` (neu, 2026-12-10, P1): 43 Testdateien in `crates/contextra-store/tests/{fault,core}/` sind nicht eingebunden und werden nie kompiliert (u. a. `wal_lifecycle_crash_point_matrix`, `group_commit_test`). Entscheidung: je Datei einbinden und an die Aktor-API anpassen oder löschen, wenn sie nur entfernte APIs (WAL-HMAC, Altpfad) prüft. Arbeitspaket: Vorbedingung `WPS-07`, Rest mit `WPS-12`/`WPS-14`.
- `SB-19` (neu, 2026-12-10, P1; Cache-Teil behoben 2026-12-11, Store PLAN Schritt 2): Block-Cache ignoriert das RAM-Budget. `create_block_cache_with_shards` (`crates/contextra-store/src/sstable/block_cache.rs:352`) klemmt die Kapazität auf mindestens 512 MiB, `recovery.rs` übergibt 64; `max_ram_mb` begrenzt den Cache also nicht. Zusätzlich wächst der Replay-RSS je Zwischen-Flush um ca. 0,7 MiB (offene L0-SST-Reader): T-REPLAY-RSS-1 misst 35 MiB bei 256 MiB WAL, 59 MiB bei 1 GiB (Gate < 64 MiB, knapp). Nutzen: Budget-Treue nach I-STO-12; Risiko: Leselatenz bei kleinerem Cache, Benchmark-Baselines. Arbeitspaket: Store WPS-09/WPS-11.
- `EN-01` (neu, 2026-12-10, P0, ✔ Code): `Engine::create_collection` vergab die `CatalogColId` lokal als `len() + 1`, der Store-Aktor zählt je Mandant. Ab dem zweiten Mandanten (oder nach Neustart) zeigten Handles auf eine fremde oder nicht vorhandene Collection; gebunden wurde zudem der Platzhalter-Fingerprint `default-fp`. `Engine::collection` kannte nur einen flüchtigen Zwischenspeicher. Lösung: Id und Dimension aus dem Store-Katalog lesen, Fingerprint als Parameter, `Engine::collections`. Tests `crates/contextra-engine/tests/catalog.rs` (rot vor Fix).
- `EN-02` (neu, 2026-12-10, P0, ✔ Code): Nach sauberem `close` und Reopen war jedes Dokument unsichtbar (`get` → `NotFound`, Suche leer), weil `EngineApplier::restore` Manifeste und ACL-Bitmaps nicht aus Segmenten herstellt (offener „Engine-Schritt 2“ aus WPS-03). Lösung: `Engine::open` lädt Manifeste je Sicht aus dem KV-Bestand neu. Tests `collection_is_found_after_reopen`, `acl_survives_clean_reopen`. Offen: `tainted` wird nach Reopen nicht hergestellt (`EN-03`).
- `EN-03` (neu, 2026-12-10, P1): `tainted`-Bitmap fehlt nach `restore` (Segmente tragen das Flag nicht in die Sicht). Folge: `recall` markiert nach Neustart ungeprüfte Inhalte nicht mehr. Lösung: Flag im Segment-Freeze mitführen (Store) oder Datensätze beim Reload lesen (Engine, O(Slots)).
- `EN-1` (PLAN engine §3, 2026-12-11, P0, ✔ Code): `erase(Slots)` meldete `Gated` mit reiner RAM-Sperre, nach Neustart wieder lesbar. Sofortmaßnahme: `EraseTarget::Slots` → `CapabilityUnsupported` (`erase_slots_is_rejected_without_durable_gate`). Behoben (engine Schritt 1): Retire-Commit vor jeder Stufe, `purged` über `LsmStorage::erasure_kernel`; Tests `crates/contextra-engine/tests/erase.rs`.
- `EN-2` (PLAN engine §3, 2026-12-11, P0, ✔ Code): `Principal` mit fremdem Mandanten las gesperrte Inhalte und Schlüssel eines anderen Mandanten. Lösung: `build_scope` lehnt `principal.tenant != handle.tenant` mit `NotFound` ab (`I-ENG-9`, `foreign_principal_sees_nothing`).
- `EN-3` = `EN-03` (P0 nach PLAN engine): Taint nach Neustart erst nach Top-k gefiltert. Behoben (engine Schritt 3): `Engine::open` liest die Taint-Markierung je Collection per Präfix-Scan der `ChunkRecord`s; Test `taint_excluded_before_topk_after_reopen`.
- `EN-4`/`EN-6` (PLAN engine §3, 2026-12-11, P1, ✔ Code): `candidate_k * 2` lief bei großem `k` über (Panic bzw. Prozessende mit `panic = "abort"`); falsche Anfragedimension lieferte still 0 Treffer. Lösung: `validate_query` (`1 ≤ k ≤ MAX_SEARCH_K`, Dimension = gebundene Dimension), `saturating_mul` in `signals.rs`. Tests `search_with_huge_k_is_rejected_not_panicking`, `search_wrong_dim_is_rejected`.
- `EN-5` (PLAN engine §3, 2026-12-11, P1, ✔ Code): `DurabilityOutcomeUnknown` wurde zu `Internal` (`D-89`). Lösung: `map_commit_outcome`, `reembed_bind_fingerprint` und Katalog-Commits nutzen `CommitOutcome::into_result`. Test `commit_outcome_unknown_keeps_class`.
- `EN-7` (PLAN engine §3, 2026-12-11, P2, ✔ Code): Dekodierfehler im Applier und in der Hydration wurden verschluckt (`D-93`). Lösung: `ApplyInvariantViolation` bzw. typisierter Fehler; Tests `decode_tests::*`.
- `EN-10` (neu, 2026-12-11, P1, ✔ Code): `parse_manifest_key` nutzte `TenantId::try_new`, das die 0 (`SYSTEM`) ablehnt. `KvDelete` entfernte Manifeste des System-Mandanten daher nie aus der Sicht. Gefunden durch EN-7, Test `manifest_key_parsing_separates_foreign_from_corrupt`.
- `FA-01` (neu, 2026-12-10, P1): Fassade `contextra` auf die V3E-Engine-API (`Engine`/`CollectionHandle`) neu aufgesetzt (`D-141`); `agent_memory`, `boot`, `query_rewriter` (`W-132`) und die Integrationstests der Alt-API entfernt. `contextra-mcp` und `contextra-cli` nutzen noch die Alt-API (`Contextra`-Collections, `chunker`, `ChunkWrite`, `EraseOptions`, `EmbeddingFingerprint`) und sind deshalb vorübergehend aus `default-members` genommen. Lösung: Portierung auf `CollectionHandle` (cli `F0.2`, mcp `F1.8`), danach wieder aufnehmen. Offen bleibt auch die Provider-Fabrik im Builder (contextra `PLAN.md` Schritt 1).
  - Stand 2026-12-10: Bench portiert (`922b9a169`, `engine_harness::BenchStore`). `contextra-mcp` portiert auf `CollectionHandle`; Werkzeuge ohne Engine-Gegenstück melden ehrlich `CapabilityUnsupported`. cli offen, deshalb bleiben mcp und cli vorerst außerhalb von `default-members`.
  - Stand 2026-12-11: cli portiert (`src/mcp.rs`: `contextra::open` statt `open_text_only`/`open_with_config`, Fingerprint als Bytes `anbieter:modell:dim`); Release-Binary baut wieder. Der Start-Abgleich gegen gebundene Fingerprints (früher `verify_stored`) entfällt bis `FA-02`; ein Modellwechsel fällt erst beim Anlegen einer neuen Collection als `ModelMismatch` auf, bestehende Collections werden ungeprüft geöffnet.
- `FA-02` (neu, 2026-12-10, P1): MCP-Gate `F0.2c` (Fingerprint-Abgleich beim Start) offen. Die Engine speichert den Fingerprint im Katalog (`t:…:c:…:fp`), legt ihn aber nicht offen; `check_fingerprints` meldet deshalb mit gesetztem Fingerprint `CapabilityUnsupported`. Lösung: `CollectionHandle::bound_fingerprint()` in der Engine, dann Abgleich in `degraded.rs`. Arbeitspaket `F1.8`.
- `FA-03` (neu, 2026-12-10, P2): MCP schreibt je Dokument genau einen Chunk. Der Chunker liegt in `contextra-ingest`, die Kante mcp→ingest ist nach `capabilities.toml` nicht erlaubt. Lösung: Chunking über die Fassade `contextra` anbieten (Ingest-Pfad) statt Kante. Arbeitspaket `F0.6`/`F1.8`.
- `FA-04` (neu, 2026-12-10, P2): MCP-Werkzeuge ohne Engine-Gegenstück melden `CapabilityUnsupported`: `drop_collection`, `erase` mit Scope `collection`, `await: "purged"`, `erase_status`, `erase_dry_run`, `backfill_pending` mit Embedder. Lösung: je Fähigkeit Engine-API ergänzen (Collection-Drop, Purge-Await, Erase-Status), dann freischalten. Arbeitspaket `F1.8`.
- `FA-05` (neu, 2026-12-10, P3, Vorbefund): `prompt_injection::tests::test_detect_recursive_precomputed_patterns_performance` misst Wanduhrzeit im Debug-Build gegen 1 s; allein 0,99 s, unter Last bis 1,5 s (flaky). Grenze nicht anheben; Lösung: Detektor beschleunigen oder Messung in einen Bench verlagern.
- `SB-09` (Update 2026-12-10, ✔ Code + Test, WPS-07): WAL-Segment wird je Segment einmal geöffnet, Schreibpuffer wiederverwendet, Gruppen nach Bytes begrenzt; `T-WAL-1` grün. Offen: SB-18-Tests einbinden, Messung `E-ST2`, `strace`-Gate.
- `SB-18` (Update 2026-12-10, ✔ Test): Alle 43 verwaisten Testdateien entschieden. Eingebunden: `lsm_lifecycle`, `lsm_robustness_fixes` (ohne SALT-Test, Pfad seit WPS-09 entfernt). Gelöscht (prüften nur entfernte APIs: `Wal`-Typ, HMAC-Kette, Schlüsseldatei-Migration, `rollback_to_tx`, SSI-Tracking des Altpfads, oder die vor `D-89` gültige Erwartung „abgebrochener Commit nie sichtbar“): 41 Dateien. Ersatz über `submit_commit`: `tests/fault/group_commit_actor.rs` (200 parallele Commits + Replay-Parität, Fehler in einer Gruppe gegen Neustart nach `D-89`, Torn Write im Aktorpfad). `close_waits_for_in_flight_commit` hing endlos (`TxMatch::Tx` vergleicht im Aktorpfad die `CommitSeq`), behoben und mit Zeitgrenze versehen.
- `SB-23` (neu, 2026-12-10, P2): Fällt eine Folgegruppe aus, bevor der Applier die vorige, bereits dauerhafte Gruppe publiziert hat, erhält deren Aufrufer `DurabilityOutcomeUnknown` („store poisoned prior to applier step“), obwohl der Frame dauerhaft ist. Vertragskonform (`D-89`), aber unnötig unscharf. Lösung: Quittung `Committed` nach erfolgreichem `fsync` vor dem Poison-Check der Folgegruppe zustellen. Arbeitspaket: `F3.2`. Beleg: `failed_group_append_outcomes_agree_with_restart`. **Behoben 2026-12-11** (store Schritt 6): Applier prüft nur eigenen Anwendungsfehler; Test `durable_group_reports_committed_when_next_fails`.
- `SB-24` (neu, 2026-12-10, P2): Nach `compact_collection` (WPS-10, `D-149`) bleibt Generation `g` physisch liegen (Datensätze und alte Manifest-Versionen bis zur LSM-Compaction); ein `erase` nach dem Cutover erfasst die `g`-Kopien nur über den bestehenden Präfix-Scope der Collection. Vektor- und Text-Sichten schlüsselt der `EngineApplier` beim Cutover um (erledigt 2026-12-10); offen bleibt der öffentliche Einstieg `Engine::compact` mit Auslöser nach `D-95`. Während Phase A ist der Flush gesperrt (`flush_mutex`), bei Schreiblast droht `Overloaded`; Frame-Größe wächst mit der Zahl lebender Manifeste. Entscheidung: offen, Arbeitspaket `V4`/`F3.4`.
- `SB-25` (neu, 2026-12-10, P1, Q1): Loom-Ziele `loom_gate`/`loom_txn` kompilieren nicht: `src/csg2.rs` (u. a. `check_segment_ref`, Zeilen 775/803/899) nutzt `crate::manifest`, das unter `--cfg contextra_loom` ausgeblendet ist (`lib.rs:37`). Damit ist die Loom-Prüfung seit WPS-02/03 ohne Beleg. Nutzen: Loom wieder als Gate; Risiko gering (cfg-Gating). Arbeitspaket: Store Q1. **Erledigt** (Q1, `8463788df`): `cfg(not(contextra_loom))` an den Manifest-Pfaden in `csg2.rs`; `loom_gate` 2/2, `loom_txn` 10/10, `loom_sync_facade` 1/1 grün.
- `SB-26` (neu, 2026-12-10, P2, Q1): `d94_from_wire_allowlist_gilt` rot auch durch den Store: `CommitSeq::from_wire` in `src/csg2.rs:763,767` (Sichtbarkeitsfelder der Segmente). Entweder Allowlist um den Segment-Dekoder erweitern (er ist Plattenformat wie Manifest/`vis_table`) oder typisierten Dekoder nutzen. Engine-Fundstellen (`collection/mod.rs:181`, `search/scope.rs:93`) gehören zur Engine. Arbeitspaket: Store Q1. **Erledigt** (Q1, `3b5fa56d1`): Segment-Dekoder nutzt `vis_table::{ins_from_wire, ret_from_wire, ret_to_wire}`, Plattenformat unverändert; Store-Anteil von `d94` grün (Engine-Rest bleibt).
- `SB-27` (neu, 2026-12-10, P3): I-STO-1…6 sind im Repo nicht definiert; die Store-`PLAN.md` verwies auf „PLAN §8“ einer früheren Fassung. Nicht rekonstruiert. Nutzen: prüfbare Invariantenliste; Arbeitspaket: Store WPS-00, Klärung mit Nutzer.
- `SB-28` (neu, 2026-12-10, P1, Q1): Open-Race in `LsmStorage::open_full`: Die rein lesende Vorprüfung (`inspect_store_format`, `keys.hdr`) lief nur vor `acquire_dir_lock`, ihr Befund galt danach weiter; ein neues MANIFEST entstand in zwei Schritten (Header+Snapshot, dann `append(StoreFormat)`). Folgen: (1) parallele Öffner lehnten fälschlich mit „MANIFEST v2 without store_format=7“ ab (`lsm_lifecycle::parallel_open_drop_never_overlaps` rot); (2) Absturz zwischen beiden Schritten machte das Verzeichnis dauerhaft unöffenbar; (3) veraltetes `Fresh` übersprang die Open-Inventur (WPS-05); (4) **ein verschlüsselter Store ließ sich ohne Passphrase öffnen**, wenn `keys.hdr` zwischen Vorprüfung und Sperre entstand. **Erledigt** (Q1): `preflight()` läuft vor der Sperre (Schutz für `D-92`) und erneut unter der Sperre (maßgeblich), Leseordnung Verzeichnis vor `keys.hdr`; `Manifest::create_fresh` schreibt Header+Snapshot+`StoreFormat` atomar (Temp, `fsync`, Rename), byte-gleich zur bisherigen Folge und zum Rollover, also kein Formatwechsel. Tests `tests/core/open_preflight_race.rs` (3, vorher rot) und `parallel_open_drop_never_overlaps` je 50/50 grün. Offen: Verzeichnisse, die ältere Binaries mit genau diesem Absturz hinterlassen haben, bleiben abgelehnt (Produktentscheidung, nicht automatisch heilen).
- `SB-29` (neu, 2026-12-10, P1, Q2): Restore-Lücke nach Purge. Der WAL-Schnitt des Purge (`erase_wal_cut`) schrieb einen `FusedFlush` ohne Artefakte, schob `applied_seq` vor und löschte das WAL bis zum Schnitt; nach einem Absturz vor dem nächsten Flush fiel `open` auf Replay ab 0 zurück und lieferte still Teil-Sichten (Verstoß `I-STO-8`, §6.9). **Erledigt** (Q2): Der Schnitt schreibt die Sichten als Segment-Delta wie ein normaler Flush (gesperrte Slots ohne Nutzdaten, `D-99`); kein Formatwechsel. Tests `T-SEG-4`, `T-SEG-5`, zwei Crash-Zeilen in `tests/core/wps_erase_segments.rs`. Offen: Altbestände mit der Lücke sind nicht heilbar.
- `GX-1` (✔ 2026-12-10, graph `G0`: eine `clippy.toml`-Quelle, Arch-Gate `clippy_konfig`; tatsächlich 108 Treffer in 32 Dateien statt nur `path_rag`/`cascade`, behoben per `ahash`; dabei D-93-Verstoß in `is_entity_deleted` gefunden und behoben) (neu, 2026-12-10, P2): `crates/contextra-graph/clippy.toml` ersetzt das Workspace-`clippy.toml` vollständig (Clippy liest nur die nächstgelegene Datei); `disallowed-types`/`disallowed-methods` greifen im Graph-Crate nicht. Am HEAD nutzen noch `path_rag/*` und `cascade.rs` `std::collections::{HashMap,HashSet}`. Lösung: eine `clippy.toml`-Quelle, Arch-Gate. Arbeitspaket: graph `G0` (`F1.1`).
- `GX-2` (✔ behoben in graph `G5`, `D-150`; neu 2026-12-10, P2): Graph-Snapshot-Abfragen wandeln die Store-Sequenz in `TxId::new(seq_no)` (`csr/graph_index/mod.rs:129,171`), entgegen SPEC §6.9. Feature `graph` ist aus, daher ohne Wirkung auf 1.0. Arbeitspaket: graph `G5`.
- `GX-3` (✔ behoben in graph `G5`, `D-150`; neu 2026-12-10, P3): Unbestätigte Schreibvorgänge `staged_*` liegen im veröffentlichten Leser-Snapshot (`csr/inner/mod.rs:44-46`). Arbeitspaket: graph `G5`.
- `GX-4` (neu, 2026-12-10, P3, Hypothese): Schreib-Guard veröffentlicht beim `Drop` eine volle Kopie (`csr/inner/mod.rs:218-221`); vermutete Mitursache von `Spez. P-03`. Belegen oder verwerfen per Profil. Arbeitspaket: graph `G6`. **Stand:** teilweise ✔ 2026-12-11: superlineare Ursachen (Vollkopie `doc_to_edges`, Kompaktierung alle 1 000 Kanten) behoben, Einfügen jetzt linear; Einzel-`apply` bleibt 8–20 µs/Kante (Snapshot je `apply`), `D-45` nur gebündelt annähernd erreicht (Details `crates/contextra-graph/PLAN.md` §3).
- `GX-5` (neu, 2026-12-10, P3): Engine nutzt `contextra-graph` am HEAD nicht mehr (kein Treffer in `src`); offen bleiben Port-/Typ-Symbole `GraphCollectionMutation`, `RoleId`, `HyperEdgeId`, `CommunityResolver`, `path_rag_at`, `GraphTraversalStrategy::PathRag`. Arbeitspaket: graph `G1`/`G2` (`F1.7`). **Stand:** ✔ 2026-12-10 graph `G2`: Port-/Typ-Symbole entfernt.
- `GX-6` (neu, 2026-12-10, P2): Reihenfolgekonflikt `F1.5` (SPEC §11 Nr. 19) vor `F1.7` (Nr. 21): `bincode` in `hyperedge.rs`, das erst `F1.7` löscht. Entscheidung: Rückfrage R1 (graph `PLAN.md` §10).
- `GX-7` (neu, 2026-12-10, P3): `D-64` („n-äre Relationen“) und das `D-45`-Gate `hyperedge_2ary_insert` sind durch `D-134` gegenstandslos, aber nicht als ersetzt markiert. Entscheidung: Rückfrage R2. **Stand:** ✔ 2026-12-10: `D-64` und `D-45` als „teilweise ersetzt durch `D-134`“ markiert (R2 freigegeben).
- `GX-8` (neu, 2026-12-10, P3): `#![deny(dead_code)]` in `contextra-graph/src/lib.rs` sieht `pub fn` nicht (154 am HEAD). Lösung: Gate auf `pub fn`-Zahl. Arbeitspaket: graph `G2`/`G4`. **Stand:** Teilweise: Sperrklinke `g2_graph_pub_fn_sperrklinke` (100 nach `G2`, Ziel 60 in `G4`).
- `GX-9` (neu, 2026-12-10, P3): Acht Testdateien in `crates/contextra-engine/tests/` importieren `contextra_graph::CsrGraph` und sind nicht registriert (`autotests = false`): `engine_commit_crash_points`, `commit_crash_consistency`, `query_builder_scope_acorn`, `hybrid_pathrag_snapshot`, `engine_recovery_crash_windows`, `hybrid_signal_failure_semantics`, `hybrid_adaptive_overfetch`, `v0_red_hypotheses`. Toter Testcode, prüft nichts. Vorschlag: je Datei entscheiden (über `submit_commit` neu schreiben oder löschen), wie `SB-18` im Store. Risiko: gering, aber verdeckte Lücken in der Crash-Abdeckung. Arbeitspaket: Engine `V3E`.
- `GX-10` (neu, 2026-12-10, P1): `crates/contextra-engine/tests/supersedes_semantics.rs` ist registriert, kompiliert aber gegen die V3E-Engine-API nicht (`Contextra`, `ContextraConfig`, `Collection`, `ChunkWrite` fehlen). Die `E-53`-Regeln 1–4 (SPEC §8.7) sind am HEAD damit ungeprüft. Graph-`cascade.rs` trägt diese Semantik nicht (§8.7: „unabhängig vom Feature `graph`“), daher blockiert das `G2` nicht. Lösung: Test auf `Engine`/`CollectionHandle` portieren. Arbeitspaket: Engine `V1`/`F2.4`. Stand 2026-12-11 (engine Schritt 7): Regeln 1–3 auf Funktionsebene portiert und `compute_superseded_slots` an §8.7 angepasst (Quelle muss weder sichtbar noch vorhanden sein). Ende-zu-Ende offen, weil der Link-Schreibpfad fehlt (engine Schritt 7a); Datei in `ENGINE_TEST_PORTIERUNG`.
- `GX-11`…`GX-19` (neu, 2026-12-11): Befunde aus `crates/contextra-graph/PLAN.md` §3 (Revision 2). Arbeitspakete: `G5b` (`GX-12`), `G5c` (`GX-11`, `GX-13`, `GX-14`), `G6a` (`GX-16`, `GX-17`), `G6` (`GX-4`).
- `GX-15`, `GX-18`, `GX-19` (erledigt 2026-12-11, `G5a`): Traversierung und PPR ordnen total mit `total_cmp` und `EntityId` (`I-GRA-2`, Test `traverse_ties_are_stable`); Budgetrechnung sättigend (`huge_budget_config_no_panic`); `EntityId(0)` wird als `InvalidInput` abgewiesen (`reserved_entity_id_is_rejected`).
- `GX-12` (erledigt 2026-12-11, `G5b`, RG-1): Kantenidentität `(from, to, source)`, Schlüssel `__graph:edge:{from}:{to}:{source|-}`; Roundtrip-Proptest `reload_matches_ram` (`I-GRA-8`).
- `GX-11`, `GX-13`, `GX-14` (erledigt 2026-12-11, `G5c`): `GraphBatch::encode` ohne Seiteneffekt, `apply` erst nach Commit, Speicheradapter entfernt; `GraphErasure::erase_ops` liefert Löschschlüssel (Kanten und kantenlose Entitäten), Test `purge_then_reload_has_no_edges` (`I-GRA-9`); Gate-Zustand entfernt. Offen: `GraphScanner` prüft nur den RAM, Plattenschlüssel deckt der Store-Scanner ab.
- `GX-16`, `GX-17` (erledigt 2026-12-11, `G6a`): PPR über `ScopedView` ohne Graphkopie, Ausgangsgewichte unter dem Scope; kein `compact` im Lesepfad. Tests `scoped_view_matches_copy_golden`, `ppr_does_not_take_writer_lock`, `ppr_alloc` (Scope-Fall).

## 5. Anfragen (append-only)

| Datum | Von | An | Fundstelle | Benötigt | Grund |
| --- | --- | --- | --- | --- | --- |
| 2026-12-10 | `engine` | `store` | `crates/contextra-store/src/lsm/catalog_state.rs:74` | `pub fn fingerprint_key(tenant: TenantId, col: CatalogColId) -> Bytes` in `contextra_store::record` | Engine liest die gebundene Dimension beim Reopen; das Schlüsselformat ist heute in `engine/src/engine.rs` gespiegelt. |
| 2026-12-10 | `cli`/`mcp`/`e2e` (P3) | `contextra` (P1) | `crates/contextra/src/lib.rs:46-49`, `builder.rs:32`, `agent_memory.rs:31` | Kompilierbare Fassade: `Contextra::open(dir, ProviderConfig)` (ruft `contextra_infer_http::factory::build`, `D-141`), `ingest(dir)`, `search(query, k) -> {results, degraded}`, `delete(source)`, `erase(target, AwaitLevel)`, `close()`; Re-Export von `EmbeddingFingerprint`, `ErrorClass` und `ContextraError::class()` | Fassade kompiliert am HEAD nicht (Engine exportiert kein `Contextra`/`ContextraConfig`/`EmbeddingFingerprint` mehr). Damit bauen `cli`, `mcp`, `e2e` nicht; `F0.4`, `F1.8` und `E2E-0…3` sind blockiert. Fabrik in `infer-http` steht bereit (`factory::build`). |
| 2026-12-10 | `vector`/`bench` (P-Qualität) | `tools` | `tools/contextra_bench_all.py:1487-1530` | Parser für `contention_bench`/`audit_benchmarks` entfernen oder auf `contextra-vector/benches/hnsw_bench` (Gruppe `vector_index`) umstellen | Beide Benches sind gelöscht (`VEC-F01`); die Parser laufen sonst ins Leere. |
| 2026-12-10 | `ingest` (P-Ingest) | `deny.toml` (Workspace) | `Cargo.toml` `[workspace.dependencies] lopdf = "0.42"` | Ausnahme `ignore = ["RUSTSEC-<ttf-parser unmaintained>"]` mit Begründung, oder Entscheidung für einen anderen PDF-Parser | `lopdf ≥ 0.42` behebt RUSTSEC-2026-0187 (Stack-Overflow bei tief verschachtelten PDF-Objekten), zieht aber unbedingt `ttf-parser` (unmaintained, keine Lücke) nach. Ohne Eintrag bleibt `cargo deny check advisories` rot. |
| 2026-12-10 | `ingest` (P-Ingest) | Workspace (`serde_json`) | `Cargo.lock` `serde_json 1.0.151` | `cargo update -p serde_json` auf ≥ 1.0.157 | RUSTSEC-2026-0649/-0650/-0659 (u. a. Stack-Overflow beim Parsen fremder Eingaben); betrifft alle Crates, Ingest parst damit Worker-Antworten. Am HEAD bereits rot, nicht durch Ingest verursacht. |

- **EN-6** (engine, `src/collection/mod.rs` `explain`): `explain` liest das Manifest aus der Sicht statt am Snapshot des Scopes. Während eines laufenden `upsert` kann es kurz `NotFound` melden oder die Slots einer späteren Fassung erklären. `get` ist seit Schritt 8 korrigiert (Lesen über `get_at_seq_tracked` am `scope.seq`). Nutzen: konsistentes `explain`. Risiko: gering, `explain` müsste `async` werden (API-Änderung für `cli`/`mcp`). Arbeitspaket: engine Schritt 12.

- **MCP-FLAKY-1** (mcp, `src/prompt_injection/tests.rs:254`, 2026-12-11): `test_detect_recursive_precomputed_patterns_performance` misst Wanduhrzeit (1000 Iterationen) gegen eine feste Grenze. Isoliert dauert er ~0,65 s und ist grün; unter `cargo test --workspace` mit voller Parallelität brauchte er 4,1 s und war rot. Nutzen: stabile Workspace-Suite. Vorschlag: in die nextest-Gruppe `heavy` (seriell) oder als Benchmark statt Unit-Test; Grenze nicht anheben. Risiko: gering.

- **RF-5 / CK-1, CK-2, CK-3, CK-6** (checkpoint, 2026-12-11): Produktentscheidung RF-5 „behalten, zu echter Sicherung umbauen“ (Nutzer, 11.12.2026; Registereintrag mit `D-151 ff.` nach Wurzel-PLAN P0.4 steht aus). Umgesetzt in PLAN-Schritt 3: logisches Zurückrollen (`PersistentCheckpointStore`, `CheckpointGuard`/`PinGuard`, Orphan-Registry samt JSON-Statusdateien im Arbeitsverzeichnis) gelöscht. Beleg für CK-1: `contextra-store` `test_rollback_to_tx_rejects_past_commit_seq_on_append_only_mfw5`. Offen: CK-4 (Hardlink-Klon, Schritt 5), CK-5 entfällt mit dem Store-Pfad; Port-Methoden `rollback_to_tx`/`CheckpointCoordinator` in `contextra-ports` haben keinen Nutzer mehr in `checkpoint` (Rückbau beim Partner, `ports` PLAN §14).

- **EN-ORPHAN-1** (engine, `crates/contextra-engine/tests/`, 2026-12-11): `autotests = false`, aber `auto_extraction_default_enabled.rs`, `auto_extraction_runtime_mode.rs`, `auto_extraction_wiring.rs`, `openie_determinism_and_provenance.rs`, `rule_based_extraction_determinism.rs` sind weder als `[[test]]` noch als `mod` eingebunden; `auto_triple_extraction.rs` nur dem Namen nach geprüft. Diese Tests werden nie kompiliert und täuschen Abdeckung vor. Gefunden bei types Schritt 5/6 (Features und `ConfigFingerprint` dort entfernt, ohne Kompilierbeleg). Vorschlag: in ein Test-Binary aufnehmen und reparieren oder löschen (engine PLAN). Risiko: gering, nur Tests.
- **EN-MET-1** (engine, `src/metrics_names.rs`, 2026-12-14): Die Engine sendet keine Metrik. Konstanten und `record_*_safe` haben außer dem eigenen Test keine Aufrufer; sichtbar erst, seit das Modul `pub(crate)` ist. `tests/metrics_instrumentation.rs` erwartet die Messpunkte und wird nicht gebaut. Vorschlag: beim Portieren dieses Tests verdrahten und das `#[expect(dead_code)]` in `lib.rs` entfernen, sonst Modul streichen. Risiko: gering.

- **SB-30** (store, `crates/contextra-store/src/erasure/mod.rs:1887`, 2026-12-11): Die Quarantäne-Frist (`quarantine_retention`, `D-91` Nr. 3) misst ab der ersten Beobachtung im Prozess (`quarantine_first_seen`, nur im Speicher). Nach jedem Neustart beginnt sie neu; ein Store, der öfter als alle 7 Tage neu startet, löscht nie. Nutzen: Frist wird wirksam. Risiko: braucht einen dauerhaften Zeitstempel (Manifest oder Dateiname, Formatfrage, Rückfrage) und den `Clock`-Port statt `mtime`.

- **SB-31** (store, `lsm/actor.rs` `admit_request`, 2026-12-12, P0, AP-1): `submit_commit` prüft Schlüssel- und Wertgrenzen nicht. Leerer Schlüssel wird committet und ist nicht lesbar; ein Schlüssel > 65 535 Byte blockiert `flush`/`close` dauerhaft; ein 65-MiB-Wert vergiftet den Store (`MAX_VALUE_SIZE` 128 MiB gegen `MAX_MFW5_PAYLOAD_LEN` 64 MiB). Status: erledigt 2026-12-12 (AP-1, Wert-Limit 15 MiB).
- **SB-32** (store, `budget.rs` `BudgetLedger`, 2026-12-12, P0, AP-2): Zulassung erlaubt 30 % des Budgets, Auto-Flush erst ab `memtable_size_limit`; `Overloaded` bleibt ohne manuellen `flush()` bestehen, `health()` meldet `Healthy`, kein Warten bis `write_deadline` (SPEC §9.1). Status: erledigt 2026-12-12 (AP-2).
- **SB-33** (store, `lsm/actor.rs` `set_read_only_degraded`, 2026-12-12, P0, AP-3): Kein Aufrufer setzt den ENOSPC-Zustand zurück, die Flush-Schleife endet bei `ReadOnlyDegraded`; SPEC §9.1 verlangt Rückkehr ohne Neustart. Status: erledigt 2026-12-12 (AP-3).
- **SB-34** (store, `lsm/flush.rs`, 2026-12-12, P0, AP-4): Ein Flush setzt pauschal `Healthy` und verdeckt `JournalPoisoned`; ENOSPC meldet `FlushFailing`, WAL-Poison `JournalPoisoned`, Merge-Fehler fehlen. Status: erledigt 2026-12-12 (AP-4).
- **SB-35** (store, `sstable/reader.rs`, 2026-12-12, P0, AP-1): Der Leser lehnt Blöcke über 16 MiB ab, das Schreiblimit lag bei 128 MiB; ein großer Wert wurde committet und blockierte danach jeden `flush`. Status: erledigt 2026-12-12 (mit `SB-31`).
- **SB-36** (store, `lsm/ops/cutover.rs`, 2026-12-12, P1): `CompactCutover` schreibt alle Manifeste in einen WAL-Frame (64 MiB). Große Collections werden seit `SB-31` sauber abgelehnt (vorher Poison), lassen sich aber nicht kompaktieren. Status: offen.
- **SB-37** (store, `lsm/actor.rs` WAL-Schreibpfad, 2026-12-12, P1): Jeder Fehler beim WAL-Anhang vergiftet den Store, auch ENOSPC; `R-10` verlangt `ReadOnlyDegraded`. Dafür muss der Teilschreibrest abgeschnitten (`set_len` + Sync, sonst Poison) und der Nonce-Zähler trotz Fehlschlag weitergezählt werden, sonst droht Nonce-Wiederverwendung. Fail-closed, kein Datenverlust, aber Neustart nötig. Status: offen, Rückfrage (Weg mit möglichem Datenverlust).

## `contextra-text`: TG-9 bis TG-33 (2026-12-12, Auftrag „Text produktionsreif“, WP-T0)

Fundstellen relativ zu `crates/`. „geprüft“ = am HEAD `d7bf2f0b1` unter Rust 1.89.0 nachgesehen; „übernommen“ = aus dem Auftrag, Nachweis erfolgt im genannten Paket.

| ID | Befund (Fundstelle) | Entscheidung | WP | Stand |
| --- | --- | --- | --- | --- |
| TG-9 | Engine dupliziert `TextTail` und BM25 (`contextra-engine/src/apply/views.rs:169`, `search/signals.rs:117`) | Nach `contextra-text` verschieben; Orakel ist ein Flat-Scan im Test | T4 | geprüft |
| TG-10 | BM25 `k1`: SPEC `05` Z. 109 und `text/src/bm25.rs:27` 1,5, Engine `signals.rs:162` 1,2 | f64, Default 1,5/0,75; Messung in `evidence/` | T4 | geprüft |
| TG-11 | `MAX_SEARCH_K` 10 000 (`text/src/types.rs:83`) gegen 1 000 (`contextra-types` `misc.rs:89`); stilles `min` (`inverted/index_struct.rs:676`); Pipeline-Default `Truncate` (`tokenizer.rs:351`) | Nur `types::MAX_SEARCH_K`, Fehler statt Kürzen | T2/T4 | geprüft |
| TG-12 | `fingerprint` ohne Wörterbuch-Inhalte (`tokenizer.rs:661`), keine `ANALYZER_VERSION`, nichts persistiert | Version und Fingerprint; Persistenz erst nach Rückfrage R-1 | T2/T3 | geprüft |
| TG-13 | Vier Analysewege (`tokenizer.rs`, Engine `tokenize_deterministic`) | Ein Eintritt `analyze` | T2 | geprüft |
| TG-14 | Mehrfachemission in `GermanMorphTokenizer` verzerrt `doc_len`/`tf` | Termmodell mit Positionsinkrement | T2 | geprüft |
| TG-15 | Toter Zweig `!is_uppercase()` nach Lowercasing (`tokenizer.rs:239`, `:609`) | Entfernen | T2 | geprüft |
| TG-16 | Handgebautes `Nfkc`, kein NFC (`tokenizer.rs` `NormalizationPolicy`) | NFC vor Faltung (R-5) | T2 | geprüft |
| TG-17 | Zwei Stoppwortlisten; geteilter Splitter ohne Domänen (`tokenizer.rs:58`) | `AnalyzerConfig`, eine Liste je Sprache | T2 | übernommen |
| TG-18 | Kennungen nur für URL/E-Mail geschützt (Regex) | Linearer Scanner, Doppel-Emission | T2 | geprüft |
| TG-19 | Offsets über `input.find(..).unwrap_or(0)` (`tokenizer.rs:644`) | Offsets streichen | T2 | geprüft |
| TG-20 | `Box::leak` ×3 (`domain/mod.rs:61,77,78`), globale `OnceLock` | Ohne Leak | T2 | geprüft |
| TG-21 | Kompositazerlegung ohne Golden- und Negativkatalog | ≥ 500 / ≥ 100 Fälle, Zähler für Limits | T2 | übernommen |
| TG-22 | Kein Stemming | Garantiegrenze dokumentieren; Produktfrage R-10 | T12 | übernommen |
| TG-23 | `MemoryTextIndex` kopiert je Insert den Index, eigene Tombstones | Löschen | T8 | übernommen |
| TG-24 | Altpfad: `bincode`-Fallback (`posting_list.rs:315`), `block_on` (`inverted/scanner.rs:33`) | Löschen; WAND neu nur nach Messung | T8/T10 | geprüft |
| TG-25 | Dubletten in `contract.rs`/`types.rs`, zwei Fehlertypen | Ein typisierter `TextError` | T8 | geprüft |
| TG-26 | Engine-`TextTail` hält Tokens und Postings, unbegrenzt | Nur Postings und Längen, Limits | T4 | geprüft |
| TG-27 | Abfrage: `N`/`Σlen` über ganz `allowed`, Akkumulator ohne Top-k-Heap | Zähler-Schnellpfad, k-Wege-Merge | T4 | übernommen |
| TG-28 | `TextTail::insert` ersetzt Slots still (`views.rs:180`) | Gleich = No-op, abweichend = `StateConflict` | T4 | geprüft |
| TG-29 | D-133 fordert BM25F/`heading_path`; `ChunkRecord` hat nur `section_id` (`store/src/record.rs:80`) | Gesperrt bis R-3; Kodierer bleibt im Store | T11 | geprüft |
| TG-30 | `CSG2`-Text ohne Lexikon, Delta, Block-Max | Store-Thema, Rückfrage R-4 | – | übernommen |
| TG-31 | Text-Scanner/Erasure ohne Ersatz im PLAN | Vor Löschung im Store-PLAN §14 bestätigen | T7 | übernommen |
| TG-32 | Drift: `docid-128` und „null Abhängigkeiten“ in README/PLAN | Doku angleichen | T0/T12 | geprüft |
| TG-33 | 31 Testdateien prüfen überwiegend den Altpfad | Je Datei einordnen, Verhalten portieren | T8 | Zahl geprüft |

Korrekturen zum Auftrag: Das Zero-Panic-Gate (`-F`) ist für `contextra-text` am HEAD grün, nicht rot. `benchmarks/contextra-bench` führt `contextra-text` in `Cargo.toml`, im Quelltext gibt es aber keinen Aufruf.

- **EX-01…EX-24** (engine, Lückenanalyse Stand `ad1feb6cd`, eingetragen 2026-12-12). „✔“ = im Code belegt, „H“ = Hypothese, braucht erst einen roten Test. Paketnummern (`E…`) aus dem Auftrag „contextra-engine produktionsreif“.
  - `EX-01` (P0, ✔, **erledigt**, E1): `erase(Slots)` ließ das Manifest unverändert; `delete`, `upsert` und `erase(Document)` scheiterten danach am `Retire` bereits retirter Slots. Jetzt verlassen die Slots das Manifest im selben Commit (ohne Rest wird es entfernt), bereits betroffene Stände werden beim Lesen vor dem Commit gefiltert. Tests `erase_slots_then_delete_and_upsert_succeed`, `erase_all_slots_leaves_deletable_doc`.
  - `EX-02` (P0, ✔, E2, Rückfrage Format): `erase` nach `delete` unmöglich, kein Wiederaufsetzen nach Absturz zwischen Retire und `accept`.
  - `EX-03` (P0, ✔, **erledigt**, E3): `ErasureGate` war nach `(tenant, col)` geschlüsselt, nach dem Cutover verbarg es lebende Slots. Schlüssel ist jetzt `(tenant, col, gen)`; Test `gate_survives_cutover` (vorher rot). Offen: Bits abgeschlossener Aufträge und alter Generationen werden nicht aufgeräumt (RAM, bis Neustart).
  - `EX-04` (P0, H, E4): Purge deckt nur Schlüssel der aktuellen Generation; Vektoren/Postings/HNSW fehlen; `freeze*` nimmt retirte Slots mit.
  - `EX-05` (P0, ✔, **erledigt**, E5): Die vermutete ABA-Lücke besteht nicht (der Store zählt über `delete` hinweg), aber das Manifest trug eine andere Version als der Store. Folge: Ein neu angelegtes Dokument und nach jeder Compaction alle Dokumente waren weder änderbar noch löschbar. Der Store schreibt jetzt seine Version ins Manifest (Staged-Pfad und Cutover, kein Formatwechsel); die Engine meldet die zurückgelesene Version. Tests `recreated_doc_stays_writable`, `doc_stays_writable_after_cutover` (vorher rot). Bereits abweichende Stände werden nicht repariert.
  - `EX-06` (P1, ✔, E6): Applier-Fehler vergiftet den Store, `apply_batch` nicht atomar, Sicht wird bei kleinerem `gen` still ersetzt.
  - `EX-07` (P1, ✔, E8): `reembed_bind_fingerprint` scheitert immer (`ModelMismatch`); `expected_dim` kopiert.
  - `EX-08` (P1, ✔, E14): `QueryScope::build` O(Slots) je Suche.
  - `EX-09` (P1, ✔, E15): RAM-Wachstum (`TextTail` doppelt, `acl_by_label`, `restore`-Klone, `VisTable`-Overflow).
  - `EX-10` (P1, ✔, E15): `freeze_delta` O(alle Slots) unter `state.read()`.
  - `EX-11` (P1, ✔, E11/E13): `as_of`, Export/`count`, Collection-Löschung, ACL-Änderung, `compact`, Filter, Links fehlen; `compact_retired_ratio` tot.
  - `EX-12` (P1, ✔, E12): `recall` ohne `source`/`page`/`heading_path`.
  - `EX-13` (P1, ✔, E7): `SnapshotExpired`-TOCTOU in Hydration und `get`.
  - `EX-14` (P1, ✔, E7): Validierungslücken, `Internal` statt typisierter Fehler, Vektorfehler ohne Spur.
  - `EX-15` (P1, ✔, E17): `metrics_names.rs` ohne Aufrufer.
  - `EX-16` (P1, ✔, E20): 30 Testdateien in der Ratsche, kein Loom-Test.
  - `EX-17` (P2, ✔, E18): `bulk_upsert` seriell, läuft nach Vergiftung weiter, verliert die Fehlerklasse.
  - `EX-18` (P2, ✔, E16): HNSW-Job nicht abbrechbar, `close` wartet nicht; tote Aufrufe im Applier.
  - `EX-19` (P2, ✔, E9): `create_collection` in zwei Commits.
  - `EX-20` (P2, ✔, E18): `InstallKey` nutzt `RealFs` statt der konfigurierten VFS.
  - `EX-21` (P2, ✔, E18): Packer entfernt keine Unicode-Format-/Tag-Zeichen; Taint nicht im Kontext.
  - `EX-22` (P2, ✔, E18): Tokenizer-Duplikat ohne NFKC und Obergrenzen.
  - `EX-23` (P2, H, E0.2): Nachgereichte Vektoren könnten als `NoOp` verloren gehen.
  - `EX-24` (P2, ✔, Maintainer): Build-Artefakte unter `target-vec/`, `target-loom-vec/` versioniert.
  - `EX-25` (P0, H, vor E13): `delete`/`upsert`/`erase` lesen Slot-Nummern vor dem Commit, der Store ergänzt die Generation erst beim Commit. Seit `EX-05` erhöht der Cutover die Manifest-Version, ein solcher Commit endet daher mit `Conflict`. Offen: gezielter Rennen-Test und `erase(Slots)` auf Slots ohne Manifest.

## Rev. 14: Befunde der Produktspezifikation (13.12.2026)

Beschreibung, Behebung und Abnahmetest: `docs/PRODUKTSPEZIFIKATION.md` §4 (dort `F-01`…`F-18`; hier mit Präfix `PS-`, um sie von den Audit-Kennungen zu trennen). Geschlossen wird nur durch einen laufenden Test (`D-169`).

| ID | Befund | Entscheidung | Phase | `PLAN.md` | Status |
| --- | --- | --- | --- | --- | --- |
| `PS-F01` | Speicherleck bei Updates (`TextTail` entfernt nie) – kritisch | `D-156` | 2 | engine, text | behoben 13.12.2026 |
| `PS-F02` | Falsches Embedding-Modell wird akzeptiert – kritisch | `D-164` | 1 | engine | behoben 13.12.2026 (`ps_kernfehler::f02`) |
| `PS-F03` | Deutsche Suche findet Varianten nicht – kritisch | `D-157` | 2 | text, engine | behoben 13.12.2026 |
| `PS-F04` | `open()` scheitert bei fehlendem Datenverzeichnis | `D-164` | 1 | store, sys, contextra | behoben 13.12.2026 (`c2f89109f`, `ps_kernfehler::f04`) |
| `PS-F05` | `ExpectedVersion::Any` verhält sich wie eine Versionsprüfung | `D-164` | 1 | engine | behoben 13.12.2026 (`ps_kernfehler::f05`) |
| `PS-F06` | `close()` gibt die Verzeichnissperre nicht frei | `D-164` | 1 | engine, types, contextra | behoben 13.12.2026 (`ps_kernfehler::f06`) |
| `PS-F07` | `create_collection` bindet still um | `D-164` | 1 | engine | behoben 13.12.2026 (`ps_kernfehler::f07`); Rest siehe unten |
| `PS-F08` | `recall` ohne Quelle und Seite | `D-159` | 3 | engine, mcp | behoben 13.12.2026 (Engine; MCP-Ausgabe offen) |
| `PS-F09` | MCP speichert je Dokument einen Chunk | `D-160` | 3 | ingest, mcp, tests/e2e | offen |
| `PS-F10` | `supersedes` wird nie befüllt | `D-165` | 3 | engine | behoben 13.12.2026 (Pfad entfernt) |
| `PS-F11` | `with_erase_enabled` wird nie aufgerufen | `D-158` | 4 | engine | offen |
| `PS-F12` | `contextra-types` hat 151 `pub fn` (Limit 150) | `D-155` | 0 | types | erledigt 13.12.2026: 147 `pub fn` (vier ungenutzte Builder entfernt) |
| `PS-F13` | Flaky Test `t_flush_2_chain_merge_keeps_chain_le_8` | `D-169` | 0 | store | behoben 13.12.2026: Pause endet erst nach dem Beschädigen der Dateien; vorher und nachher 0/100 Fehlschläge, Ursache aus Codeanalyse |
| `PS-F14` | NUL-Byte wird ungeprüft gespeichert | `D-164` | 1 | contextra, mcp | Fassade/Engine behoben 13.12.2026 (`ps_kernfehler::f14`); mcp offen |
| `PS-F15` | `notifications/initialized` als Fehler protokolliert | `D-162` | 1 | mcp | offen |
| `PS-F16` | Latenz wächst linear mit Dokumentgröße | `D-159` | 5 | contextra-bench | offen |
| `PS-F17` | Datenordner muss existieren (gleich `PS-F04`) | `D-164` | 1 | store | behoben 13.12.2026 (mit `PS-F04`) |
| `PS-F18` | `engine()` legt Interna offen | `D-163` | 1 | contextra | behoben 13.12.2026 (`engine()` entfernt) |

**Rest zu `PS-F07` (13.12.2026):** `reembed_bind_fingerprint` kann eine bestehende Bindung nicht wechseln, weil der Store-Aktor jede abweichende Bindung mit `ModelMismatch` ablehnt (`lsm/actor.rs`, `BindFingerprint`). Damit gibt es derzeit keinen Weg, das Embedding-Modell einer Collection zu wechseln (`PS` §4.7 nennt `reembed_bind_fingerprint` als einzigen). Nutzen: Modellwechsel ohne Neuanlage. Risiko: Store-Änderung trotz Freeze, Vektoren beider Modelle dürfen nie gemischt werden.

**Offen aus Phase 2 (13.12.2026):**

- Neustart mit 20.000 Chunks (je 1 kB, Release): Folgeläufe 1,5–1,6 s, der erste Öffnungsvorgang direkt nach dem Befüllen 5,9 s (Ziel ≤ 2 s). Ursache des ersten Werts ungeklärt; in Phase 5 auf ruhiger Maschine messen.
- R@10 auf dem Realkorpus nach dem Analyzer-Wechsel nicht gemessen (Phase 5).
- Der Textindex hat in der Engine keine Obergrenze und keinen Rückstau (wie zuvor). Numerische Term-IDs fehlen.
- `crates/contextra/tests/ps_speicher.rs` braucht im Debug-Build mehrere Minuten (Schreiben und Analyse). Nutzen einer Beschleunigung: kürzere CI.

**Veraltete Aussagen (PS §8.4), auch in älteren Einträgen oben:** „Kein automatischer MemTable-Flush“ (behoben); „WAL v4 wertet beschädigte Frames pauschal als Torn“ (MFW5 unterscheidet); „HNSW-Persistenz ohne Produktionsaufrufer“ (nur `erase_and_persist` hat keinen); „`u64::MAX` in `insert.rs`“ (behoben); „Engine schreibt über `begin_transaction`“ (keine Aufrufer außerhalb von Tests); „`contextra-text` wird von `contextra-engine` genutzt“ (falsch bis `D-156` umgesetzt ist).

## Befunde contextra-cli (CL-10 bis CL-22, Stand 2026-12-13)

| ID | Sev | Befund | Status |
| --- | --- | --- | --- |
| `CL-10` | P1 | Datenverzeichnis wurde nie angelegt; `mcp --data-dir <fehlt>` scheiterte mit Exit 1. | behoben (Schritt A3: `config::ensure_data_dir`, Test `ensure_creates_missing_parents`) |
| `CL-11` | P2 | Alle Fehler Exit 1; `Box<dyn Error>` verlor die Klasse. | behoben (Schritt A4: `CliError`, `exit_code` je `ErrorClass`, Test `exit_code_per_class`) |
| `CL-12` | P2 | Logging nur in `mcp()`, ohne `EnvFilter`, ANSI in Pipes. | behoben (Schritt A4: `init_logging` in `main.rs`, `CONTEXTRA_LOG`/`RUST_LOG`, Standard `warn`). Shutdown-INFO des Stores unterdrückt; Quelle offen |
| `CL-13` | P2 | Kein Signal-Handler; Tokio-Feature `signal` fehlt. | offen (Schritt A5, braucht `mcp` Schritt 8 bzw. `close(&self)` in der Fassade) |
| `CL-14` | P2 | Keine Schiene für Verschlüsselung (Passphrase). | offen, Rückfrage Produktentscheidung |
| `CL-15` | P1 | Fassade hat kein `ingest`/`search`/`delete`/`doctor`/`OpenReport`; `engine()` öffentlich. | offen (Phase B1, `contextra`) |
| `CL-16` | P1 | Ingest-Semantik ohne Eigentümer; keine Kante `contextra` → `contextra-ingest`. | offen (Phase B1/B4) |
| `CL-17` | P2 | Collection-Name für CLI und mcp nicht festgelegt. | offen (Phase C1) |
| `CL-18` | P2 | `doctor`-Umfang undefiniert (SPEC §9.4). | offen (Phase C1) |
| `CL-19` | P2 | `search --json`-Vertrag nicht festgelegt, kein Golden-Test. | offen (Phase C1) |
| `CL-20` | P2 | Pfade: Plattformregeln fehlten. | behoben (Schritt A3: `config::Platform`, Tests `macos_and_windows_defaults`; Windows/macOS nicht ausgeführt) |
| `CL-21` | P2 | Umgebung an mehreren Stellen gelesen. | teilweise (CLI liest nur über `environment()`; `validation.rs` und `factory.rs` offen, Partner-Crates) |
| `CL-22` | P3 | Keine Prozess-Tests; `UEBERGABE.md` veraltet. | offen (Prozess-Tests ab A4 nachziehen) |

## Befunde contextra-simd und Umfeld (SM-01 bis SM-07, Stand 2026-12-14)

| ID | Sev | Befund | Status |
| --- | --- | --- | --- |
| `SM-01` | P2 | Feature `simd-avx512` war wirkungslos, AVX-512 lief trotz `D-130` („Default aus“) auf jeder CPU mit `avx512f`. | behoben (`c3c183a25`); Laufzeit auf AVX-512-Gerät ungeprüft |
| `SM-02` | P1 | `crates/contextra/src/erase.rs:69`/`:87`: `marks` und `scan` nicht gefunden, der Workspace baut am HEAD `524dac0b2` nicht. | behoben (P2 `contextra`: `marks`, `scan` und `DiskCheck` wiederhergestellt) |
| `SM-03` | P3 | `*_f32_bytes` (`dispatch.rs`) lehnen nur zu kurze Puffer ab; längere oder nicht durch 4 teilbare gehen durch, entgegen simd-`PLAN.md` §7. | offen |
| `SM-04` | P2 | Gates am HEAD rot: `d109_kein_sync_all_ausserhalb_sys` (`store/src/lsm/actor.rs`), `engine_test_portierung_ratsche`, `cargo deny check`, `docs_consistency.py`. | offen |
| `SM-05` | P3 | simd: viele unnötige `unsafe`-Blöcke um inzwischen sichere Intrinsics (hält `allow(unused_unsafe)`); viele `SAFETY`-Texte sind Floskeln ohne Invariante. | offen |
| `SM-06` | P3 | `detect_best_target` liest `CONTEXTRA_SIMD_SCALAR` aus der Umgebung (CLAUDE.md: kein `std::env::var` in der Kernlogik). | offen |
| `SM-07` | P3 | `tools/cc/unused_deps.sh` wird vorausgesetzt, existiert aber nicht; kein Generator für `API.md`. | offen |

## Befunde aus Abnahme `contextra` (Stand 2026-12-14)

| ID | Sev | Befund | Status |
| --- | --- | --- | --- |
| `CX-01` | P2 | `contextra-engine/src/metrics_names.rs`: 12 `dead_code`-Warnungen; `cargo clippy` ohne `--no-deps` scheitert. | offen (`contextra-engine`) |
| `CX-02` | P2 | `contextra-cli/tests/verify_erased.rs`: 10 `clippy::indexing_slicing`-Fehler bei `cargo clippy -p contextra-cli --all-targets`. | offen (`contextra-cli`) |
| `CX-03` | P1 | `contextra-e2e::e2e_2_degraded_then_backfill`: scheitert weiterhin mit `"pending wurde nicht nachgeholt"` (`FA-01`/`FA-04`, `backfill_pending` liefert `CapabilityUnsupported`). | offen (`contextra-engine`, `contextra-mcp`) |

## Kompositazerlegung (`contextra-text`, 14.12.2026)

| ID | Sev | Befund | Status |
| --- | --- | --- | --- |
| `TX-7` | P2 | `GermanCompoundSplitter::new()` zerlegt 611 von 954 Golden-Komposita falsch oder gar nicht (9 von 258 Negativfällen weichen ab). `data/german_words.txt` (1 256 Zeilen) fehlen Grundwörter wie `abend`, `essen`; kurze Präfixe (`ab`, `end`) erzeugen Fehlzerlegungen (`abendblatt` → `ab+end+blatt`) und damit falsche Suchterme. Nutzen: Recall und Präzision deutscher Texte. Risiko: ändert die Terme (`ANALYZER_VERSION`); das Wörterbuch braucht eine lizenzklare Quelle, nicht die Golden-Liste selbst (sonst misst der Test nichts). | offen (Wortquelle ist eine Produktentscheidung) |

