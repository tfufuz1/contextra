# Löschen personenbezogener Daten in RAG-Systemen durch Schlüsselvernichtung (Crypto-Shredding)

**Rechtslage nach DSGVO, BDSG und ergänzenden Regelwerken – überarbeitete Fassung**
**Stand der Prüfung: 25. Oktober 2026**

> Dies ist keine Rechtsberatung und kein Gutachten. Es ist eine quellenbasierte Arbeitsgrundlage. Verbindliche Aussagen zur Löschwirkung eines Produkts, insbesondere in Werbetexten, müssen von einem Fachanwalt für Datenschutzrecht oder einem Datenschutzbeauftragten geklärt werden (Prüfpunkte in Abschnitt 10).

---

## 0. Vorbemerkung, Legende, Aktualität

### 0.1 Was an der Vorfassung geändert wurde

Die Vorfassung enthielt mehrere Fehlzuordnungen, die das Ergebnis tragen sollten (insbesondere die Zuordnung der Formel „Minus zur Löschung“ zum falschen Urteil und Aussagen zu Behördenpapieren, die dort nicht stehen). Sie hing außerdem ca. 1.300 Zeilen ungeordnete Quellenlisten und Recherche-Notizen an (darunter Blogs, Anbieterseiten, ein Podcast). Beides wurde entfernt. Die Einzelkorrekturen stehen in **Anhang A**.

### 0.2 Legende

| Kürzel | Bedeutung |
|---|---|
| **[R]** | Verbindliches Recht: Gesetz, Verordnung, EuGH-/BGH-Urteil. Instanzgerichte: „[R-Instanz]“ (nicht bindend über den Einzelfall hinaus) |
| **[B]** | Auslegung durch Behörden (EDPB, DSK, Landesbehörden, SDM): nicht bindend, aber Maßstab der Aufsichtspraxis |
| **[P]** | Literatur, Praxisempfehlung, technische Normen und Standards |
| **✔** | In dieser Überarbeitung am Primärtext oder einer Primärquelle geprüft |
| **◐** | Nur über Sekundärquelle oder Leitsatz/Textausschnitt belegt; Volltext vor Verwendung prüfen |
| **○** | Aus allgemeinem Rechtskenntnisstand, in dieser Prüfung nicht verifiziert |
| **⚠** | Umstritten oder offen |

Gesetzestexte (DSGVO, BDSG, AI Act, NIS2) wurden nicht durchgehend neu gegen EUR-Lex bzw. gesetze-im-internet.de abgeglichen, soweit nicht ✔ vermerkt ist.

### 0.3 Aktualitätsübersicht der Behördenpapiere (seit 2024)

| Dokument | Stand / Version | Änderung seit 2024 |
|---|---|---|
| DSK, Orientierungshilfe KI und Datenschutz | V1.0, Mai 2024 (Rn. 26 ff. zu Betroffenenrechten, nach Zitat in DSK OH RAG, Fn. 3) ✔ | Kein Ersatz gefunden; um OH TOM (06/2025) und OH RAG (10/2025) ergänzt |
| DSK, OH empfohlene TOM bei Entwicklung/Betrieb von KI-Systemen | V1.0, Juni 2025 ◐ (Inhalt nicht geprüft) | neu |
| DSK, **OH generative KI-Systeme mit RAG-Methode** | V1.0, Oktober 2025 (Pressemitteilung 17.10.2025; 18 Seiten) ✔ | neu, einschlägig |
| BayLfD, OH KI (Verwaltung) | Stand 03/2026 ◐ (u. a. Rn. 178 ff. zu RAG, Rn. 215 zu Rekonstruktion aus Vektordatenbank) | aktualisiert, nicht im Volltext geprüft |
| EDPB, Stellungnahme 28/2024 (KI-Modelle) | 17.12.2024 ✔ | keine Änderung gefunden |
| EDPB, Leitlinien 01/2025 (Pseudonymisierung) | angenommen Januar 2025; Konsultation beendet ✔; Endfassung nicht verifiziert | ⚠ Status prüfen |
| EDPB, **Leitlinien 02/2025 (Blockchain)** | v1 April 2025; **v2 (Endfassung) 07.07.2026** ✔ | neu; enthält die einzige gefundene EDPB-Aussage zu Schlüsselvernichtung |
| EDPB, **CEF-Bericht 2025 zum Recht auf Löschung** | angenommen 10.02.2026 ✔ | neu; Backups und Anonymisierung |
| EDPB, Leitlinien Anonymisierung | in Arbeit (nach EuGH C-413/23 P) ◐ | ausstehend |
| HmbBfDI, Diskussionspapier LLMs | 15.07.2024 ✔ | laut Literatur ggf. aufgegeben (◐, nicht verifiziert) |
| DSK, Entschließung „IT-Hersteller in die Verantwortung nehmen“ | **12.12.2025** ✔ | neu |
| SDM Baustein 60 „Löschen und Vernichten“ | **V1.0a (SDM V2.0), gültig seit 02.09.2020** ✔ | ⚠ Prüfen, ob in aktuellem SDM eine neuere Fassung existiert (die Vorfassung nannte fälschlich „V2.0“) |
| NIST SP 800-88 | **Rev. 2, 26.09.2025**; Rev. 1 zurückgezogen ✔ | Vorfassung zitierte undatiert |
| Digital Omnibus on AI | Verordnung (EU) 2026/1744 vom 08.07.2026, ABl. 24.07.2026 (◐ Sekundärquellen) | Hochrisiko-Fristen verschoben |

---

## 1. Löschpflicht und Löschbegriff (Art. 17 DSGVO)

### 1.1 Pflicht und Auslöser

- **[R]** Art. 17 Abs. 1 DSGVO verpflichtet den Verantwortlichen, Daten *unverzüglich* zu löschen, wenn einer der sechs Gründe vorliegt (lit. a Zweckwegfall, b Einwilligungswiderruf ohne andere Grundlage, c Widerspruch, d Unrechtmäßigkeit, e rechtliche Verpflichtung, f Dienste nach Art. 8). Die Pflicht besteht auch ohne Antrag (so auch SDM Baustein 60, S. 2 ✔ **[B]**). Die Antwortfrist auf Anträge richtet sich nach Art. 12 Abs. 3 DSGVO (grundsätzlich ein Monat) ○.
- **[R]** Ausnahmen: Art. 17 Abs. 3 (siehe Abschnitt 7).

### 1.2 Kein gesetzlicher Löschbegriff, keine vorgeschriebene Methode

- **[R]** Die DSGVO definiert „Löschung“ nicht. Art. 4 Nr. 2 DSGVO nennt „Löschen“ und „Vernichtung“ nebeneinander als Formen der *Verarbeitung* (✔ Wortlaut nach Sekundärquellen). Folgen: (a) Die Löschung selbst ist Verarbeitung und unterliegt Art. 5 und Art. 32 DSGVO; (b) das Nebeneinander beider Begriffe wird teils so gelesen, dass Löschen nicht zwingend physische Vernichtung bedeutet (so die österreichische Datenschutzbehörde, Bescheid vom 05.12.2018, DSB-D123.270/0009-DSB/2018 ◐ **[B]**).
- **[R]** Eine bestimmte technische Methode schreibt die DSGVO nicht vor (technikneutral, **[P]** herrschende Auffassung ○).
- **[B] SDM, Baustein 60, S. 1–3 ✔:** Löschen ist das *Unkenntlichmachen* gespeicherter personenbezogener Daten. Danach darf keine Person mehr identifizierbar sein, der Informationsgehalt darf nicht oder nach allgemeinem Ermessen nur unwahrscheinlich reproduzierbar sein (Verweis auf ErwGr 26). Die Löschung ist erst vollzogen, wenn auch keine Kopie oder Replikation mehr beim Verantwortlichen oder Auftragsverarbeiter besteht. „Vernichtung“ meint die Zerstörung des Datenträgers und ist eine unwiderrufliche Form des Löschens. Das SDM nennt abgestufte Methoden (Datenbank-Löschbefehle mit anschließender Reorganisation und Überschreiben, Wipe-Tools, Überschreiben ganzer Datenträger unter Beachtung von Wear-Leveling, physische Zerstörung). Nicht ausreichend sind danach u. a. einfache Betriebssystem-Löschbefehle, Schnellformatierung und bloße Nutzungsverbote. **Kryptografisches Löschen wird dort als Methode nicht genannt**; das SDM verlangt aber Regeln zum Umgang mit und zum Löschen von Schlüsseln verschlüsselter Daten (M60.P09, M60.P10).
- **[R-Instanz] OLG München, Urt. v. 22.03.2022 – 18 U 1697/21 Pre ◐:** Der Löschbegriff ist autonom auszulegen; der Löschanspruch schließt ein, dass gelöschte Daten nicht erneut verarbeitet werden.

### 1.3 ⚠ Umstritten: Kann Anonymisierung die Löschpflicht erfüllen?

| Position | Fundstelle | Status |
|---|---|---|
| Ja, Anonymisierung ist ein „Minus“ zur Löschung und kann die Löschpflicht erfüllen, *wenn die betroffene Person sie verlangt* | **OLG Dresden, Urt. v. 03.02.2026 – 4 U 292/25** (Verfahren gegen Meta; Leitsatz nach dsn-group, 09.04.2026; juris-Ref. D_NJRE001633156) **[R-Instanz]** ◐ | Kein BGH/EuGH-Urteil dazu bekannt |
| Anonymisierung ist Unterfall der Löschung | LG München II, Urt. v. 14.03.2025 – 14 O 1461/24, Rn. 27–34 (Leitsatz) **[R-Instanz]** ◐ | |
| Löschpflicht durch Anonymisierung erfüllbar | BfDI, Positionspapier Anonymisierung (2020) **[B]** ◐; österr. DSB 2018 **[B]** ◐ | |
| Vorbehalt: In der Praxis wird häufig nur pseudonymisiert oder maskiert; das genügt nicht als Löschung | **EDPB, CEF-Bericht 2025 (angenommen 10.02.2026), Issue 7** **[B]** ✔ (Presse-/Kanzleiberichte, Abschnitt 4.2.7 laut Inhaltsverzeichnis) | EDPB bereitet Anonymisierungsleitlinien vor ◐ |

> **Korrektur zur Vorfassung:** OLG Dresden **4 U 1278/21** (14.12.2021) betrifft eine Inkasso-Streitigkeit mit namensgleicher Person und die Frage, wie gesetzliche Aufbewahrungspflichten und Löschanspruch zusammenwirken (siehe Abschnitt 7). Es enthält die „Minus“-Aussage **nicht**.

### 1.4 Speicherbegrenzung und Datenminimierung

- **[R]** Art. 5 Abs. 1 lit. e DSGVO erlaubt personenbezogene Speicherung nur so lange, wie für den Zweck erforderlich; lit. c verlangt Beschränkung auf das notwendige Maß. Art. 25 Abs. 2 S. 2 DSGVO bezieht die Speicherfrist ausdrücklich in die datenschutzfreundlichen Voreinstellungen ein ✔.
- **[B] DSK OH RAG (10/2025), S. 10 und S. 12 f. ✔:** Bei der Datenaufbereitung sollen nicht erforderliche personenbezogene Daten entfernt oder anonymisiert werden; die Auswahl der in die Vektordatenbank übernommenen Dokumente ist der zentrale Hebel der Datenminimierung. Der Umfang personenbezogener Daten im LLM selbst verringert sich durch RAG nicht.
- **[B] EDPB-Leitlinien 02/2025 (v2), Rn. 50 mit Fn. 23 ✔:** Technische Unmöglichkeit kann nicht zur Rechtfertigung von Verstößen herangezogen werden (Verweis auf Art. 25 Abs. 1 und den ChatGPT-Taskforce-Bericht, Mai 2024, Rn. 7). Die Aussage steht im Blockchain-Kontext, ist aber allgemein formuliert.

---

## 2. Kryptografisches Löschen (Crypto-Shredding)

### 2.1 Rechtlicher Ausgangspunkt

- **[R]** Verschlüsselung ist eine Sicherheitsmaßnahme (Art. 32 Abs. 1 lit. a DSGVO) und kann Pseudonymisierung sein (Art. 4 Nr. 5). Pseudonymisierte Daten bleiben personenbezogen, solange Zusatzinformationen (hier: Schlüssel) existieren (ErwGr 26 ○).
- **[R]** ErwGr 26 stellt auf Mittel ab, die „nach allgemeinem Ermessen wahrscheinlich“ genutzt werden, einschließlich Kosten, Zeitaufwand, zum Zeitpunkt der Verarbeitung verfügbarer Technologie und technologischer Entwicklungen ○.
- **[R]** Relativer Ansatz zum Personenbezug: EuGH C-582/14 (Breyer, 19.10.2016) ○ und **EuGH C-413/23 P (EDPS/SRB, 04.09.2025)** ○ (Volltext prüfen): Ob Daten personenbezogen sind, kann aus Sicht dessen zu beurteilen sein, der sie hat und über vernünftigerweise einsetzbare Mittel zur Re-Identifizierung verfügt. Für den Verantwortlichen, der den Schlüssel hält, bleiben die Daten personenbezogen.
- **Schlussfolgerung (Argumentation, keine gesicherte Rechtslage) [P]:** Sind *alle* Schlüsselkopien unwiederbringlich vernichtet, kann der verbleibende Chiffretext für jede Stelle ohne vernünftigerweise einsetzbare Mittel nicht mehr identifizierbar sein. Ob das rechtlich als „Löschung“ oder als „Anonymisierung“ zu führen ist, ist ⚠ **offen**; beide Wege laufen auf dieselbe Wirksamkeitsprüfung hinaus.

### 2.2 Aussagen der Aufsichtsbehörden

| Quelle | Aussage | Reichweite |
|---|---|---|
| **EDPB, Leitlinien 02/2025 (v2, 07.07.2026), Rn. 51 ✔ [B]** | Nach Löschung des Entschlüsselungsschlüssels sind verschlüsselte Daten unverständlich, *„bis“* der Algorithmus gebrochen wird, Entschlüsselungstechniken fortschreiten oder der Schlüssel bereits kompromittiert wurde. Verschlüsselte personenbezogene Daten sind weiterhin personenbezogen. Selbst perfekt implementierte Verschlüsselung wird bei unbegrenzter Speicherung von der Zeit überholt. | Nur Blockchain; Übertragung auf RAG ist Analogie |
| Rn. 52 ✔ | Gleiche Logik für Hash mit geheimem Schlüssel oder Salt: Nach Löschung des Schlüssels/Salts soll der Hash nicht mehr verknüpfbar sein, sofern Algorithmus und Schlüssel intakt blieben | |
| Rn. 63 ✔ | Löschung muss *wirksam* sein; Löschung off-chain-Daten kann zukünftige Identifizierung verhindern, „abhängig von der genauen Methode und den Fakten“ | |
| Rn. 85, 96 ✔ | Notfallplan zum Austausch von Algorithmen; Risikobewertung berücksichtigt Obsoleszenz und Quantencomputer, mit periodischer Neubewertung | **Hier**, nicht in 01/2025, stehen die in der Vorfassung genannten Brechungsrisiken |
| Rn. 103–104 ✔ | Erasure by design; Daten „effektiv anonymisieren“, was voraussetzt, dass zusätzliche (off-chain) Daten gelöscht werden, die indirekt identifizieren könnten; verschlüsselte oder gehashte Daten *nicht* auf die Blockchain | |
| **EDPB, Leitlinien 01/2025 (Pseudonymisierung)** | Pseudonymisierte Daten bleiben personenbezogen (Kernaussage ✔). Eine ausdrückliche Aussage „Schlüsselvernichtung = Löschung“ wurde **nicht verifiziert**. | ○ |
| **EDPB, CEF-Bericht 2026 ✔ [B]** | Pseudonymisierung/Maskierung genügt nicht als Löschung; vollständige Anonymisierung kann genügen | Gilt für Anonymisierungsbehauptungen allgemein |
| **DSK / Landesbehörden** | **Keine ausdrückliche Aussage** zu Crypto-Shredding gefunden. SDM verlangt Schlüssel-Lösch- und -Handhabungsregeln (M60.P09/P10). Die DSK OH RAG erwähnt Crypto-Shredding **nicht**. | ⚠ offen |
| **ICO (UK)** | Für Backups reicht „beyond use“, bis ein Überschreiben möglich ist; ICO-Leitfaden steht seit dem Data (Use and Access) Act (19.06.2025) unter Überprüfung ◐ | Kein UK-Statement zu Crypto-Shredding verifiziert; UK-Recht, nur vergleichend |
| **CNIL** | In dieser Prüfung **nicht belegt** | ○ |

### 2.3 Normen und technische Standards **[P]**

| Standard | Befund | Status |
|---|---|---|
| NIST SP 800-88 **Rev. 2** (26.09.2025) | Cryptographic Erase (CE) als Purge-Methode unter strengen Voraussetzungen (Abschn. 3.2; FAQ Q9, Stand 16.07.2026). Rev. 2 verlagert den Fokus auf ein Sanitisierungsprogramm mit Verifikation und Validierung; gerätespezifische Technik: IEEE 2883:2022 | ◐ (FAQ-Voraussetzungen nicht gelesen) |
| ISO/IEC 27040 | Behandelt Speichersicherheit inklusive Sanitisierung; die Vorfassung behauptete, die Norm „akzeptiere“ Schlüsselvernichtung | ○ prüfen |
| ISO/IEC 27001:2022, A.8.10 / A.8.24 | Allgemeine Kontrollen (Löschung von Informationen; Kryptografie); keine konkrete Aussage zu Crypto-Shredding | ○ |
| BSI IT-Grundschutz CON.6 | Anforderungen u. a. zur Auswahl geeigneter Lösch- und Vernichtungsverfahren (A4); Fassung prüfen (SDM referenziert Stand 02/2020) | ✔ (über SDM) |
| **BSI TR-02102** | Regelt kryptografische Verfahren und Schlüssellängen, **nicht** das Löschen; die Vorfassung ordnete ihr zu Unrecht eine Löschempfehlung zu | ○ |
| DIN 66399-1/-2 | Vernichtung von *Datenträgern*; SDM: für personenbezogene Daten Sicherheitsstufe 4 oder höher geeignet. Trifft keine Aussage zu Crypto-Shredding | ✔ (über SDM) |
| DIN 66398, ISO/IEC 27555 | Löschkonzept (siehe Abschnitt 4) | ◐ |

### 2.4 Grenze zwischen Löschen und Unkenntlichmachen

Maßgeblich ist, ob nach der Schlüsselvernichtung der personenbezogene Informationsgehalt von keinem Beteiligten mit vernünftigerweise einsetzbaren Mitteln reproduzierbar ist (SDM; ErwGr 26). Das hängt an Bedingungen, die in einem Löschkonzept belegt werden müssen **[P]**:

1. Schlüsselgranularität (pro Betroffenem/Dokument/Wissensbasis), sonst Kollateralverlust oder unvollständige Löschung.
2. Vernichtung **aller** Schlüsselkopien (KMS, HSM, Backups des Schlüsselspeichers, Escrow, Swap, Crash-Dumps; vgl. EDPB 02/2025 Rn. 87).
3. Kein unverschlüsselter Parallelbestand (Embeddings, Volltextindex, Caches, Logs, temporäre Dateien, Kontexte bei einem externen LLM-Anbieter).
4. Verbleibende Metadaten (Dokument-IDs, Größen, Zeitstempel, Schlüssel-IDs) dürfen nicht re-identifizieren.
5. Algorithmenwahl und Austauschverfahren (EDPB 02/2025 Rn. 85, 96).
6. Nachweisbarkeit (Abschnitt 4).

> **Korrektur zur Vorfassung:** Es gibt **kein** Urteil, das Crypto-Shredding als ausreichend anerkennt. Die Vorfassung stützte das auf eine falsch zugeordnete Entscheidung. Auch die Aussage, Gerichte sähen den Chiffretext „als hinreichend anonymisiert“ an, ist nicht belegt.

---

## 3. Restdaten und Rückstände (Backups, Logs, Caches, Indizes, Embeddings)

### 3.1 Backups

- **[B] SDM, Baustein 60, S. 2 und S. 5 ✔:** Die Löschpflicht betrifft grundsätzlich auch Sicherungskopien. Das heißt aber nicht, dass in jedem Backup zum gleichen Zeitpunkt gelöscht werden muss. Fällt der Aufwand einer integritätswahrenden Einzellöschung mit dem planmäßigen Überschreiben des Backups zusammen, kann dann gelöscht werden. **In jedem Fall** muss nach einer Rücksicherung eine unmittelbare erneute Löschung erfolgen (M60.S10) und ein Überwachungsprozess dafür bestehen (M60.P08). Bei hohem Schutzbedarf kommen außerplanmäßige „Korrekturläufe“ in Betracht (S. 7 f.). Eine konkrete Höchstfrist nennt das SDM nicht.
- **[B] EDPB, CEF-Bericht 2025 (10.02.2026) ✔ (Abschn. 4.2.6, S. 20 nach Kanzleibericht):** Backups schützen die Integrität; je nach Setup ist nicht immer ratsam, Backups zu verändern. Kritisiert werden uneinheitliche Praktiken, die sich nur auf automatisches Überschreiben oder feste Intervalle stützen. Empfehlung: anerkannte Standards zur sicheren Löschung einhalten, die Löschung verifizieren und nachweisen können.
- **[B] LfDI Baden-Württemberg, „Best Practices“ aus dem CEF-Bericht ◐:** Backups strukturell schützen (z. B. zu löschende Daten durch Zufallszeichen ersetzen), Löschung überprüfen und nachweisen.
- **[B] ICO (UK) ◐:** Backup-Daten „beyond use“ halten, bis das Überschreiben nach etabliertem Plan erfolgt.
- **⚠ Nicht belegt:** Die Vorfassung behauptete, die Landesbeauftragten aus **Bayern, Baden-Württemberg und Berlin** hätten Rotationszyklen von „30, 60 oder 90 Tagen“ akzeptiert. Dafür wurde **keine Primärquelle** gefunden. Ein Bericht erwähnt eine frühere strengere Haltung des BayLfD (Orientierungshilfe Löschung, Stand 2022; ◐). Konkrete Fristen sind **Praxisempfehlung [P], nicht Behördenvorgabe**.
- **[R] § 35 Abs. 1 BDSG ist hier nicht anwendbar ✔:** Die Norm gilt nur „im Fall nicht automatisierter Datenverarbeitung“ und nicht, wenn die Daten unrechtmäßig verarbeitet wurden (S. 3). Zudem bestehen Zweifel an der Unionsrechtskonformität (DSK-Kurzpapier Nr. 11, 2017 ◐ **[B]**). Die Vorfassung führte „§ 35 BDSG analog“ für Backups an; das trägt nicht.
- **Gerichtliche Entscheidungen** zu Fristen oder Verhältnismäßigkeit der Backup-Löschung wurden **nicht gefunden** (das ist kein Beleg ihrer Nichtexistenz).

### 3.2 Logs, Caches, temporäre Daten, Indizes

- **[B] SDM S. 2 f. ✔:** Auch Protokolldaten mit Personenbezug unterliegen der Löschpflicht, meist mit eigener Rechtsgrundlage und Zweckbindung; temporäre Daten sind zu löschen; automatisches Löschen von Temp-Dateien ist oft nur ein Austragen aus dem Dateisystem (M60.P04).
- **[P] RAG-spezifische Rückstandsquellen** (technische Einschätzung, zu validieren): Vektorindex mit „Soft Delete“/Tombstones, Segment-Merges im Volltextindex, Query-/Prompt-Historien, Embedding-Caches, LLM-Kontext-Caches, Swap/Crash-Dumps, Telemetrie. Ein Preprint (arXiv 2606.18497, Juni 2026, ◐ nicht geprüft) behandelt ausdrücklich, dass soft-gelöschte Embeddings in HNSW-Indizes rekonstruierbar bleiben können; als Hinweis auf zu testendes Verhalten, nicht als Beleg.
- **[B]** Das SDM verlangt, dass Löschen ohne Integritätsverlust im Restbestand möglich sein muss (M60.D01/D02/S04) und Kopien erfasst werden (M60.P14).

### 3.3 Sind Vektor-Embeddings personenbezogene Daten? ⚠ Offen

| Aussage | Fundstelle | Wertung |
|---|---|---|
| EDPB prüft die Anonymität von **KI-Modellen**: Das Modell ist nur anonym, wenn direkte (auch probabilistische) Extraktion *und* Gewinnung durch Abfragen jeweils „insignifikant“ wahrscheinlich sind; Prüfung im Einzelfall | **Stellungnahme 28/2024 (17.12.2024)** ✔ **[B]** | Betrifft **Modelle**, nicht Vektordatenbanken eines RAG-Systems. Die Vorfassung wendete sie falsch an und sprach von „fundamentaler Widerlegung“. |
| In RAG-Systemen speichert die Vektordatenbank typischerweise Chunk, Tokensequenz und Vektor gemeinsam (Glossar); für das RAG-Subsystem ist eine Rechtsgrundlage nötig, weil das Embedding-Modell die Daten der Referenzdokumente verarbeitet und die Vektordatenbank sie speichert | **DSK OH RAG, S. 5 f., 13 f., 17 f. ✔ [B]** | Behandelt den Inhalt der Vektordatenbank als personenbezogenen Verarbeitungsgegenstand, ohne eine Invertierbarkeitsprüfung auszuführen |
| Embeddings sind nicht nachvollziehbar; Angriffe wie Membership Inference/Model Inversion sind zu berücksichtigen | DSK OH RAG, S. 4, 10 f. ✔ | |
| Rekonstruktion aus der Vektordatenbank als Risiko | BayLfD OH KI (03/2026), Rn. 215 ◐ | |
| Tokens und Embeddings *innerhalb eines LLM* sind keine personenbezogenen Daten; die bloße Speicherung eines LLM sei keine Verarbeitung | **HmbBfDI, Diskussionspapier (15.07.2024)** ✔ **[B]** | Gegenposition, aber für Modellparameter formuliert; nicht auf eine RAG-Datenbank übertragbar. Laut einer Literaturfußnote (Pesch, 08/2025) soll der HmbBfDI sie aufgegeben haben (◐ nicht verifiziert). |
| Embeddings sind per Inversionsangriff (z. B. „Vec2Text“-Forschung) zum Teil rekonstruierbar | Technische Forschung ○ (Quelle vor Verwendung prüfen) | Belegt technische Möglichkeit, nicht die Rechtslage |

**Bewertung:** Keine Entscheidung und keine Leitlinie stellt verbindlich fest, dass jedes Text-Embedding personenbezogen ist. Wegen der gemeinsamen Speicherung mit dem Chunk-Text, der Verknüpfung über IDs und der Rekonstruktionsmöglichkeiten ist die **vorsichtige Praxis**, Chunks, Vektoren und Indizes wie personenbezogene Daten zu behandeln. Die Vorfassung ordnete das als „gesichert“ ein; das ist unzutreffend.

**Folgerung für das Produkt [P]:** Für die Löschwirkung müssen alle Repräsentationen (Quelldokument, Chunk, Vektor, Volltextindex, Cache, Log) *im Wirkungsbereich der Schlüsselvernichtung* liegen oder anderweitig nachweisbar entfernt werden.

---

## 4. Löschnachweis und Rechenschaftspflicht

### 4.1 Gesetzliche Anforderungen **[R]**

- **Art. 5 Abs. 2 DSGVO:** Der Verantwortliche muss die Einhaltung der Grundsätze nachweisen können.
- **Art. 24 Abs. 1:** geeignete technische und organisatorische Maßnahmen *und* Nachweis; regelmäßige Überprüfung.
- **Art. 25 Abs. 1, 2:** Datenschutz durch Technikgestaltung und Voreinstellung, einschließlich Speicherfrist.
- **Art. 32 Abs. 1:** Sicherheit der Verarbeitung (u. a. lit. a Verschlüsselung, lit. d regelmäßige Überprüfung der Wirksamkeit).
- **Art. 30 Abs. 1 lit. f:** vorgesehene Löschfristen im Verarbeitungsverzeichnis ○.
- **Art. 17 Abs. 2, Art. 19:** Informationspflichten gegenüber Empfängern/anderen Verantwortlichen ○.
- **EuGH C-340/21 (14.12.2023) ○:** Im Streit muss der Verantwortliche die Angemessenheit seiner Sicherheitsmaßnahmen nachweisen (Volltext prüfen).

### 4.2 Rechtsprechung zum Nachweis

- **AG Lörrach, Urt. v. 03.03.2025 – 3 C 1099/24 [R-Instanz] ◐:** Streit zwischen Nachbarn um Videoaufnahmen. Das Gericht verurteilte zur Löschung, wies aber den Anspruch auf einen *Löschnachweis* ab: Art. 5 Abs. 2 DSGVO enthalte nur eine abstrakte Nachweispflicht, keinen Anspruch der betroffenen Person ohne Streitfall; ein dauerhaft aufbewahrter Löschnachweis widerspreche zudem der rückstandslosen Löschung (Bericht ppc.land, 14.04.2025). **Einschränkungen:** erstinstanzlich, kein RAG-Bezug, Volltext (landesrecht-bw.de) vor Verwendung prüfen. Die Vorfassung ergänzte, der Verantwortliche genüge seiner Nachweispflicht „durch Löschkonzepte und eidesstattliche Versicherung“; das steht in der geprüften Berichterstattung **nicht**.
- **Gegenläufig (Auftragsverarbeiter-Konstellation):** OLG Dresden, **4 U 940/24** (Datum nicht verifiziert; ◐ Sekundärberichte): Das verantwortliche Unternehmen muss sich die Löschung durch den Auftragsverarbeiter nach Vertragsende nachweisen lassen; die bloße Ankündigung genügt nicht. Das spricht gegen die Annahme, Nachweise seien generell entbehrlich.
- **Aufsichtspraxis [B]:** EDPB-CEF-Bericht 2026: Löschung verifizieren und nachweisen können ✔.

### 4.3 SDM Baustein 60 und Löschkonzept **[B]** ✔

Das SDM (Baustein 60, V1.0a, S. 5 f., 9 f.) verlangt bzw. empfiehlt u. a.:

| Maßnahme | Ref. |
|---|---|
| Löschfristen festlegen und schriftlich im Verzeichnis von Verarbeitungstätigkeiten dokumentieren | M60.P01, P02 |
| **Löschkonzept**; hilfreich ist DIN 66398 (Löschregeln mit Löschfrist und Startzeitpunkt) | M60.P03 |
| Berechtigungs- und Rollenkonzept (wer prüft, ordnet an, führt aus) | S. 6 |
| Löschbarkeit auf Ebene Datenfeld/Datensatz/Gruppe mit beherrschbarem Aufwand, ohne Integritätsverlust | M60.D01, D02, S04 |
| Protokollierung von Löschungen **und** datensparsame Ausgestaltung: Protokolle dürfen keine Daten enthalten, für die eine Löschpflicht besteht; Löschdokumentation ohne Inhaltsdaten | M60.S05, S06; S. 7 |
| Überwachung von Löschfristen, automatisierte Löschung, Möglichkeit zum Aussetzen automatischer Läufe | M60.S07–S09, P06 |
| Rücksicherung: erneute Löschung und Überwachungsprozess | M60.S10, P08 |
| Regeln zu Verschlüsselungsschlüsseln zu löschender Daten und zum Löschen von Schlüsseln | M60.P09, P10 |
| Dokumentation von Anzahl und Speicherort von Kopien | M60.P14 |
| Löschgrund bei Methodenwahl berücksichtigen | M60.P07 |
| Löschpflichten bei Auftragsverarbeitern vertraglich absichern | M60.P05 |

> **Korrektur zur Vorfassung:** Die dort genannten „Mindestinhalte laut SDM“ (fünf Punkte, u. a. „Task-ID 1045“) stammen nicht aus dem SDM. Sie sind eine Praxisliste. Oben steht, was Baustein 60 tatsächlich enthält.

### 4.4 Das „Lösch-Paradoxon“ (Nachweis versus Rückstandslosigkeit)

Auflösung nach SDM und AG Lörrach **[B]/[R-Instanz]**: Nachweis über *Metadaten* der Löschung (Zeitpunkt, System, Verfahren, Ergebnis, Prüfwert), nicht über Inhalt oder Klartext-Identifikatoren der betroffenen Person. Wo eine pseudonyme Lösch-ID mit dem Betroffenen verknüpfbar bleibt, ist diese selbst personenbezogen und braucht Grundlage, Zweck und Frist ⚠ (**umstritten**, ob und wie lange ein Löschnachweis mit Personenbezug zulässig ist; AG Lörrach argumentiert dagegen, Piltz verweist auf Art. 11 DSGVO, Quelle ◐).

---

## 5. Rolle des Anbieters und des Anwenders

### 5.1 Einordnung des Anbieters

- **[R]** Maßgeblich sind die tatsächlichen Verhältnisse, nicht Vertragsbezeichnungen (Art. 4 Nr. 7, 8; Art. 28 Abs. 10). **[B]** EDPB-Leitlinien 07/2020 zu Verantwortlichem/Auftragsverarbeiter (V2.0, 07.07.2021; Verweis nach EDPB 02/2025 Fn. 14 ✔).
- **[B] DSK OH RAG, S. 3 ✔:** Die Orientierungshilfe unterstellt ein *On-Premise-Szenario beim Verantwortlichen*; bei Verteilung auf mehrere Betreiber (Auftragsverarbeitung, gemeinsame Verantwortlichkeit) ergeben sich weitere Aspekte.
- **[P] Ergebnis:** Ein Anbieter, der Software lizenziert und **keinen** Zugriff auf Klartext, Chunks, Vektoren oder Schlüssel hat und keine personenbezogenen Daten empfängt, ist für diese Daten in der Regel **weder** Auftragsverarbeiter **noch** Verantwortlicher. **Das ändert sich, sobald** er z. B. Fernwartung mit Datenzugriff, Telemetrie mit Personenbezug, Hosting, Schlüssel-Escrow/-Recovery, Lizenz-/Update-Server mit Nutzerdaten oder Weiterleitung an externe LLM-Dienste betreibt ⚠ (Einzelfallprüfung). Für gemeinsame Verantwortlichkeit ist **EuGH C-40/17 (Fashion ID, 29.07.2019)** einschlägig (nicht C-649/17, siehe Abschnitt 6) ○.
- **Berufsgeheimnisse:** Hat der Anbieter Zugriff auf geheimnisgeschützte Daten, kommen Pflichten nach § 203 Abs. 3, 4 StGB (mitwirkende Personen) hinzu ○.

### 5.2 Herstellerverantwortung

- **[R]** Art. 25 DSGVO richtet sich an den **Verantwortlichen**. ErwGr 78 S. 4 ermutigt Hersteller, den Datenschutz zu berücksichtigen (○ Wortlaut prüfen). **[B]** EDPB-Leitlinien 4/2019 (V2.0, 20.10.2020) rufen Hersteller zur Unterstützung auf (◐).
- **[B] DSK-Entschließung vom 12.12.2025 ✔:** Die DSK fordert *de lege ferenda* Herstellerverantwortung, auch für Art. 25 DSGVO. Das ist **geltendes Recht nicht**; die Vorfassung gab dies im Ergebnis richtig wieder.
- **Weitere Produktregulierung (zusätzlich zur DSGVO) ○:** Ein RAG-System ist nach dem DSK-Glossar ein KI-System im Sinne des Art. 3 Nr. 1 AI Act ✔; der Anbieter kann „Anbieter“ (Art. 3 Nr. 3) sein. Außerdem können Cyber Resilience Act (VO (EU) 2024/2847; Meldepflichten ab 11.09.2026, Hauptpflichten ab 11.12.2027) einschlägig sein; Anwendbarkeit prüfen.

### 5.3 Pflichten des Anwenders (Verantwortlicher) **[R]**

Rechtsgrundlage für die Verarbeitung in Referenzdokumenten, Chunks und Vektordatenbank (Art. 6, ggf. 9; DSK OH RAG S. 13 f. ✔), Löschkonzept und Löschfristen (Art. 5, 17, 30), TOM (Art. 24, 25, 32), Erfüllung von Betroffenenrechten (Art. 12 ff.), ggf. Datenschutz-Folgenabschätzung (Art. 35), Verträge bei externen Dienstleistern (Art. 28), Drittlandtransfer. Die DSK betont, dass der Verantwortliche die Eignung des Systems prüfen und dokumentieren muss (OH RAG S. 12, 14).

### 5.4 Produktversprechen und Werbung (UWG) **[R] ○, ⚠**

- Irreführende geschäftliche Handlungen (§ 5 Abs. 1, § 5a UWG); Anspruchsberechtigte u. a. Mitbewerber und Verbände (§ 8 Abs. 3 UWG). Unzutreffende Behauptungen von Zertifizierung oder behördlicher Billigung sind besonders riskant (Anhang zu § 3 Abs. 3 UWG, Nr. 2 und 4).
- **Analogie [P]:** Der BGH stellt bei mehrdeutigen Umweltwerbungen strenge Anforderungen an Aufklärung in der Werbung selbst (BGH, 27.06.2024 – I ZR 98/23, „klimaneutral“ ○). Ob dies auf Datenschutzversprechen übertragbar ist, ist offen; Rechtsprechung zu Löschversprechen von Software wurde nicht gefunden.
- **Vertragsrecht ○:** Werbeaussagen können Beschaffenheit vereinbaren (Sachmangel, § 434 BGB; Schadensersatz, §§ 280 ff. BGB; bei Verbrauchern ggf. §§ 327 ff. BGB).
- **Formulierungsansatz statt Pauschalversprechen:** Beschreiben, *was technisch geschieht* (z. B. „Vernichtung der Dokumentschlüssel; betroffen sind Quelldokument, Chunks, Vektor- und Volltextindex der jeweiligen Wissensbasis; nicht erfasst sind externe Backups und Kopien außerhalb der Anwendung“), *welche Voraussetzungen* gelten (Konfiguration, Schlüsselmanagement) und dass der **Anwender** die rechtliche Gesamtverantwortung trägt. Begriffe wie „garantiert“, „DSGVO-konform“, „erfüllt Art. 17 automatisch“ vermeiden.

---

## 6. Gerichtliche Entscheidungen

| Gericht, Az., Datum | Gegenstand / Relevanz | Status |
|---|---|---|
| EuGH C-131/12 (Google Spain, 13.05.2014) | Auslistung aus Suchmaschinen nach RL 95/46; Grundrechtsabwägung; **vor** Geltung der DSGVO | ○ |
| EuGH C-460/20 (08.12.2022) | **Auslistung** bei offensichtlicher Unrichtigkeit, ohne vorherige gerichtliche Entscheidung. Die Vorfassung sprach unpräzise von „Löschpflicht aus Suchmaschinen“. | ○ |
| EuGH C-129/21 (Proximus, 27.10.2022) | Art. 17 Abs. 2 DSGVO: angemessene Maßnahmen, andere Verantwortliche über das Löschverlangen zu informieren | ○ |
| EuGH C-582/14 (Breyer, 19.10.2016); **C-413/23 P (EDPS/SRB, 04.09.2025)** | Relativer Personenbezug, Pseudonymisierung | ○ Volltext prüfen |
| EuGH C-340/21 (14.12.2023) | Nachweis der Angemessenheit von Sicherheitsmaßnahmen liegt beim Verantwortlichen | ○ |
| EuGH **C-40/17** (Fashion ID, 29.07.2019) | Gemeinsame Verantwortlichkeit. **Die Vorfassung nannte dafür fälschlich C-649/17.** | ○ |
| EuGH **C-649/17** (Bundesverband der Verbraucherzentralen/Amazon EU, 10.07.2019) | Verbraucherrechte-Richtlinie (Kontaktangaben); **keine** Löschentscheidung | ○ (Hinweis aus der Fragestellung) |
| BGH VI ZR 10/24 (18.11.2024, Scraping) | Nach meiner Kenntnis geht es um Schadensersatz bei Kontrollverlust (Art. 82), nicht um Löschansprüche; die Vorfassung ordnete es als Löschentscheidung ein | ○ prüfen |
| OLG München, 22.03.2022 – 18 U 1697/21 Pre | Löschbegriff autonom; Löschanspruch umfasst Nicht-Wiederverarbeitung | ◐ |
| **OLG Dresden, 14.12.2021 – 4 U 1278/21** | Inkasso, namensgleiche Person: Aufbewahrungspflichten sind **je Datum** zu prüfen; Verantwortlicher muss Datenbestand so organisieren, dass Zugriff auf rechtswidrig gespeicherte Daten unterbleibt; Schwärzung als Löschhandlung bei Geschäftskorrespondenz | ◐ |
| **OLG Dresden, 03.02.2026 – 4 U 292/25** | Anonymisierung als „Minus zur Löschung“ | ◐ |
| LG München II, 14.03.2025 – 14 O 1461/24 | Anonymisierung als Unterfall der Löschung | ◐ |
| AG Lörrach, 03.03.2025 – 3 C 1099/24 | Kein Anspruch auf Löschnachweis | ◐ |
| OLG Dresden, 4 U 940/24 | Löschnachweis des Auftragsverarbeiters | ◐ (Datum offen) |
| OLG Nürnberg, Hinweisbeschl. v. 11.06.2025 – 3 U 383/25 | Darlegungs- und Beweislast beim Löschanspruch | ◐ nur Titel, nicht gelesen |

**Zu Unzulänglichkeit technischer Löschversuche:** Es wurde keine Entscheidung gefunden, die ein Löschverfahren wegen technischer Unzulänglichkeit beanstandet *oder* Crypto-Shredding billigt. Die Vorfassung behauptete zusätzlich „bisher keine deutschen Urteile“ als Beleg der Unbedenklichkeit; eine Negativaussage ist nicht belegbar und wurde gestrichen.

---

## 7. Sonderlagen: Aufbewahrungspflichten, Berufsgeheimnis, § 35 BDSG

### 7.1 Art. 17 Abs. 3 DSGVO **[R]**

Keine Löschpflicht, soweit die Verarbeitung erforderlich ist u. a. zur Erfüllung einer rechtlichen Verpflichtung oder öffentlichen Aufgabe (lit. b), für Archiv-/Forschungs-/Statistikzwecke (lit. d) oder zur Geltendmachung, Ausübung oder Verteidigung von Rechtsansprüchen (lit. e). Anstelle der Löschung kommt Einschränkung der Verarbeitung nach Art. 18 in Betracht (Praxis ○).

### 7.2 Aufbewahrungsfristen (korrigierte Fristen)

| Unterlagen | Frist | Norm |
|---|---|---|
| Bücher, Aufzeichnungen, Inventare, Jahresabschlüsse, Lageberichte, Eröffnungsbilanzen | 10 Jahre | § 147 Abs. 1 Nr. 1, Abs. 3 AO; § 257 Abs. 1 Nr. 1, Abs. 4 HGB |
| **Buchungsbelege** (z. B. Rechnungen) | **8 Jahre** (seit 01.01.2025, BEG IV, BGBl. 2024 I Nr. 323); für Banken, Versicherungen, Wertpapierinstitute weiter 10 Jahre | § 147 Abs. 3 AO; § 257 Abs. 4 HGB ✔ (◐ Sekundärquellen) |
| Handels- und Geschäftsbriefe (auch E-Mails) | 6 Jahre | § 147 Abs. 1 Nr. 2, 3 AO; § 257 Abs. 1 Nr. 2, 3, Abs. 2 HGB |
| Patientenakte/ärztliche Dokumentation | 10 Jahre nach Abschluss der Behandlung (soweit nicht länger) | § 630f Abs. 3 BGB; § 10 Abs. 3 MBO-Ä (Stand 2015, nach SDM S. 8 ✔) |

> **Korrektur zur Vorfassung:** „6 Jahre (§ 257 HGB) bzw. 10 Jahre (§ 147 AO)“ war veraltet und vereinfacht. § 203 StGB ist eine **Schweigepflicht**, keine Aufbewahrungsnorm.

### 7.3 Wirkung auf RAG-Systeme

- **[R-Instanz] OLG Dresden 4 U 1278/21 ◐:** Aufbewahrungspflichten sind auf das *einzelne Datum* zu prüfen; sie rechtfertigen keine dauerhafte Speicherung rechtswidrig erlangter Daten.
- **[P]** Das aufbewahrungspflichtige *Original* (Archiv) und die *RAG-Repräsentationen* (Chunk, Vektor, Index) sind getrennte Verarbeitungen mit eigener Grundlage. Eine Aufbewahrungspflicht rechtfertigt nicht automatisch die Weiternutzung im aktiven Retrieval. In der Praxis: Aus dem Index entfernen oder sperren, Original im Archiv unter Aufbewahrungsregeln belassen. ⚠ Wie die Behörden die Einschränkung (Art. 18) im Index konkret verlangen, ist nicht geregelt.
- **Besondere Kategorien/Berufsgeheimnisse [B]:** Das SDM verlangt bei hohem Schutzbedarf strengere Lösch- und Backup-Maßnahmen (S. 7 f. ✔).

### 7.4 § 35 BDSG **[R] ✔**

- **Abs. 1:** Nur bei *nicht automatisierter* Datenverarbeitung und geringem Interesse der betroffenen Person; dann Einschränkung statt Löschung. S. 3: gilt nicht bei unrechtmäßiger Verarbeitung.
- **Abs. 3:** Ergänzend bei satzungsmäßigen oder vertraglichen Aufbewahrungsfristen.
- **⚠ Unionsrechtliche Zweifel** an der Vereinbarkeit mit Art. 23 DSGVO (DSK-Kurzpapier Nr. 11 ◐).
- **Folgerung:** Für RAG-Vektordatenbanken und automatisierte Backups ist § 35 Abs. 1 BDSG **nicht anwendbar**. Die Vorfassung kam zum selben Ergebnis, aber mit der falschen Begründung (Verfügbarkeit granularer Löschung statt Tatbestandsmerkmal „nicht automatisiert“).

---

## 8. KI-spezifische Aussagen (Training, Indizes, Recht auf Vergessenwerden bei RAG)

### 8.1 DSK-Papiere

- **DSK, OH KI und Datenschutz (V1.0, Mai 2024) [B] ◐:** Zu Betroffenenrechten Rn. 26 ff. Die Vorfassung gab an, KI-Systeme müssten löschen können und Filter seien „unzureichender Ersatz“; **diese Aussage wurde nicht verifiziert** und ist hier nicht übernommen.
- **DSK OH RAG (V1.0, Oktober 2025; Pressemitteilung 17.10.2025) [B] ✔:**
  - RAG-Methode ändert nichts am Training des LLM; ein rechtswidrig trainiertes Modell bleibt auch im RAG-System rechtswidrig trainiert (S. 3).
  - Informationen in der Vektordatenbank lassen sich im Gegensatz zu im LLM Gelerntem „einfach aktualisieren, löschen und beauskunften“ (S. 8).
  - Löschung erfolgt „technisch durch Löschung von Einträgen in einer Datenbank“ und Entfernen aus den Referenzdokumenten; die Einträge sind direkt adressierbar (S. 13).
  - **Aber:** Betroffenenrechte in KI-Modellen sind „weitgehend ungelöst“ und wirken auf RAG-Systeme zurück; Löschung im Sprachmodell bleibt ein Problem (S. 13 f.). Transparenz, Zweckbindung und Betroffenenrechte im Gesamtsystem sind einzelfallabhängig zu prüfen (S. 14).
  - **Crypto-Shredding wird nicht erwähnt.** Die Vorfassung schrieb der DSK die Klammer „oder durch Crypto-Shredding unbrauchbar gemacht“ zu; das steht nicht im Papier.
- **DSK OH TOM KI (06/2025) ◐:** nicht ausgewertet.

### 8.2 EDPB

- **Stellungnahme 28/2024 ✔:** Anonymität von KI-Modellen im Einzelfall; Berechtigtes Interesse als Rechtsgrundlage; Folgen unrechtmäßiger Entwicklung. Aufsichtsbehörden können bei Verstößen im Entwicklungsstadium u. a. die Löschung (Teile) des Datensatzes oder erneutes Training anordnen können (◐ Kanzleiberichte). Die DSK verweist für RAG-Nachnutzung auf Szenario 2, Rn. 124 ff., und für risikomindernde Maßnahmen auf Rn. 96 ff. (DSK OH RAG, Fn. 16 ✔).
- **Zum Recht auf Vergessenwerden bei RAG konkret:** Eine EDPB-Aussage speziell zu RAG wurde nicht gefunden. Die einschlägige Behördenaussage ist die DSK OH RAG.

### 8.3 Einordnung

Die RAG-Datenbank ist nach Auffassung der DSK gezielt löschbar; **was als ausreichende Löschmethode gilt**, lässt die OH offen. Dass Schlüsselvernichtung eine anerkannte Umsetzung ist, ist ⚠ **nicht belegt** (Abschnitt 2).

---

## 9. EU AI Act und NIS2

### 9.1 AI Act (Verordnung (EU) 2024/1689)

- **Einordnung:** Ein RAG-System ist ein KI-System (Art. 3 Nr. 1; DSK OH RAG, Glossar ✔). Ob es *Hochrisiko-System* ist, hängt vom Einsatz ab (Anhang III, z. B. Personalwesen). Standard-Wissensbasen im Unternehmen sind es nicht automatisch.
- **Fristen ◐:** Die Hochrisiko-Pflichten für eigenständige Systeme (Anhang III) gelten nach dem **Digital Omnibus on AI** erst ab **02.12.2027** (Anhang I: 02.08.2028). Er wurde laut Sekundärquellen als VO (EU) 2026/1744 am 08.07.2026 erlassen und am 24.07.2026 veröffentlicht (Parlament 16.06., Rat 29.06.2026). **Amtsblatt vor Verwendung prüfen.** Unabhängig davon gelten u. a. KI-Kompetenz (Art. 4) und Verbote bereits.
- **Art. 10 (Daten-Governance) ○ ⚠:** Gilt für Trainings-, Validierungs- und Testdaten von Hochrisiko-Systemen. Ob eine RAG-Wissensbasis darunter fällt, ist offen (Literatur uneinig; keine behördliche Klärung gefunden).
- **Art. 12 (Aufzeichnung) ○:** Gilt nur für **Hochrisiko-Systeme**; verlangt eine automatische Aufzeichnung von *Ereignissen* zur Nachvollziehbarkeit. Er verlangt **nicht** die Protokollierung aller Eingaben und Ausgaben im Klartext (die Vorfassung überzeichnete das). Betreiber bewahren Protokolle mindestens sechs Monate auf, **sofern Unionsrecht, insbesondere Datenschutzrecht, nichts anderes vorsieht** (Art. 26 Abs. 6, Art. 19 ○). Der Konflikt mit der DSGVO ist damit gesetzlich entschärft; er ist über Protokolldesign zu lösen: Ereignis- und Metadatenprotokolle von Inhaltsdaten trennen.

### 9.2 NIS2 und Cyberresilienz

- **NIS2-Richtlinie (EU) 2022/2555 ○:** Art. 21 Abs. 2 verlangt u. a. Risikomanagementmaßnahmen, Sicherheit der Lieferkette (lit. d) und Konzepte für Kryptografie und Verschlüsselung (lit. h). Sie gilt für wesentliche/wichtige Einrichtungen, **nicht** automatisch für jeden Softwareanbieter; Kunden können Anforderungen über die Lieferkette weitergeben. Deutsche Umsetzung (NIS2UmsuCG/BSIG): Inkrafttreten und Anwendungsbereich vor Verwendung prüfen ○.
- **Krypto-Agilität:** Das Wort steht **nicht** in der NIS2-Richtlinie. Die Erwartung ergibt sich aus Art. 32 DSGVO und EDPB 02/2025 (Rn. 85, 96: Notfallplan für Algorithmenwechsel, periodische Neubewertung) sowie technischen Empfehlungen des BSI ○.

---

## 10. Punkte, die ein Fachanwalt für Datenschutzrecht oder Datenschutzbeauftragter verbindlich klären muss, bevor Produkttexte eine Löschwirkung versprechen

1. **Rechtliche Qualifikation der Schlüsselvernichtung:** Löschung (Art. 17), Anonymisierung (Minus-Theorie, OLG Dresden 4 U 292/25), Unzugänglichmachung oder bloße Einschränkung? Welche Aufsichtsbehörde (Sitz des Kunden) könnte welche Position vertreten?
2. **Relativer Personenbezug (EuGH C-413/23 P):** Entfällt der Personenbezug nach Schlüsselvernichtung für *jede* Stelle, auch den Anwender und den Anbieter?
3. **Beweis der Wirksamkeit:** Welche Prüfungen (Pentest, Schlüsselvernichtungs-Audit, Zertifizierung) belegen, dass kein Schlüsselmaterial verbleibt (KMS/HSM, RAM, Swap, Dumps, Backups)?
4. **Umfang:** Liegen Quelldokument, Chunks, Vektoren, Volltextindex, Caches, Logs, Prompt-Historie und LLM-Kontexte im Wirkungsbereich der Schlüsselvernichtung?
5. **Embeddings:** Behandlungsstrategie, solange die Rechtslage offen ist; Dokumentation der Entscheidung.
6. **Backups:** Zulässige Frist, Wiedereinspiel-Sperre (M60.S10/P08), Verschlüsselung der Backups mit separatem Schlüssel; Haltung der konkret zuständigen Aufsicht (keine belegte Frist; § 35 BDSG nicht anwendbar).
7. **Nachweis:** Welche Metadaten dürfen wie lange aufbewahrt werden (Art. 5 Abs. 2 gegen Rückstandslosigkeit; AG Lörrach; OLG Dresden 4 U 940/24)? Dürfen Lösch-IDs personenbezogen bleiben?
8. **Rolle des Anbieters:** Vertragliche und technische Festlegung, dass er keinen Zugriff hat; Behandlung von Support, Telemetrie, Updates, Key-Recovery, LLM-Anbindungen (AV, gemeinsame Verantwortlichkeit).
9. **Aufbewahrungspflichten:** Zusammenspiel mit § 147 AO, § 257 HGB (8/10/6 Jahre), § 630f BGB; Trennung Archiv und RAG-Index; Einschränkung statt Löschung.
10. **Wording:** Prüfung jeder Werbeaussage auf Irreführung (UWG), Beschaffenheitsvereinbarung (BGB), unzutreffende Zertifizierungsbehauptungen; Haftungsbegrenzung und Kundenhinweise (Verantwortung des Anwenders).
11. **KI-Verordnung:** Rolle als Anbieter; Risikoklasse typischer Einsatzszenarien; Auswirkung der verschobenen Fristen; Protokollkonzept (Art. 12/26 Abs. 6) im Verhältnis zur Löschung.
12. **NIS2/CRA:** Betroffenheit des Anbieters und der Zielkunden; Anforderungen an Kryptografie-Richtlinie und Algorithmenwechsel.
13. **Aktualität:** Entwicklung der EDPB-Anonymisierungsleitlinien, Endfassung der Leitlinien 01/2025, mögliche Neufassung SDM Baustein 60, Digital Omnibus (DSGVO-Änderungen), Entscheidungen zu Embeddings/KI-Modellen.
14. **Verifikation der mit ◐/○ markierten Fundstellen** im Volltext, vor allem OLG Dresden 4 U 292/25, LG München II 14 O 1461/24, AG Lörrach 3 C 1099/24, OLG Dresden 4 U 940/24, EuGH C-413/23 P, EDPB-CEF-Bericht S. 20.

---

## 11. Übersicht: gesichert / umstritten / offen

| # | Aussage | Status | Fundstelle | Prüfstatus |
|---|---|---|---|---|
| 1 | Löschen/Vernichten sind selbst Verarbeitung | **Gesichert** [R] | Art. 4 Nr. 2 DSGVO | ✔ |
| 2 | Die DSGVO schreibt keine bestimmte Löschmethode vor; Behörden erwarten aber risikoangemessene Verfahren und Kopienerfassung | **Gesichert** (Text) / [B] | Art. 17 DSGVO; SDM Baustein 60, S. 1–3 | ✔ |
| 3 | Verschlüsselte Daten bleiben personenbezogen, solange der Schlüssel existiert | **Gesichert** | Art. 4 Nr. 5, ErwGr 26; EDPB 02/2025 Rn. 51 | ✔/○ |
| 4 | Anonymisierung kann die Löschpflicht erfüllen | **Umstritten** (Instanzgerichte ja; EDPB skeptisch bei Praxis; Leitlinien ausstehend) | OLG Dresden 4 U 292/25; LG München II 14 O 1461/24; EDPB CEF-Bericht 2026 | ◐/✔ |
| 5 | Schlüsselvernichtung ist eine Löschung im Sinne von Art. 17 | **Offen**; keine Behörden- oder Gerichtsaussage gefunden; EDPB 02/2025 nennt Bedingungen im Blockchain-Kontext | EDPB 02/2025 Rn. 51–53, 63, 103–104, 96 | ✔ |
| 6 | Crypto Erase ist technisch anerkannte Sanitisierungsmethode (Purge) unter Voraussetzungen | **Gesichert (technisch)**, rechtliche Wirkung offen | NIST SP 800-88 Rev. 2, Abschn. 3.2, FAQ Q9 | ◐ |
| 7 | Backup: nicht sofort in jedem Backup löschen, aber Wiedereinspiel-Sperre und erneute Löschung nach Restore | **Überwiegend akzeptiert** [B]; Fristen **nicht geregelt** | SDM S. 5, M60.S10/P08; EDPB CEF 2026 (S. 20) | ✔/◐ |
| 8 | § 35 BDSG deckt Backups/RAG-Indizes | **Nein** (nur nicht automatisierte Verarbeitung; Unionsrechtszweifel) | § 35 Abs. 1 S. 1 BDSG | ✔ |
| 9 | Text-Embeddings in RAG-Datenbanken sind personenbezogen | **Offen**; vorsorglich so behandeln | DSK OH RAG S. 5 f., 13; EDPB 28/2024 (nur Modelle); HmbBfDI (Modell-intern, gegenläufig) | ✔/◐ |
| 10 | RAG-Referenzdokumente und Vektoreinträge sind gezielt adressier- und löschbar; Löschung im LLM selbst bleibt ungelöst | **[B]** | DSK OH RAG S. 8, 13 f. | ✔ |
| 11 | Keine Pflicht, der betroffenen Person einen individuellen Löschnachweis zu geben (außerhalb eines Streitfalls) | **Erstinstanzlich** | AG Lörrach 3 C 1099/24 | ◐ |
| 12 | Nachweispflicht gegenüber Aufsicht/im Streit besteht; Löschung ist zu verifizieren und nachzuweisen | **Gesichert** | Art. 5 Abs. 2, 24, 32 DSGVO; EDPB CEF 2026; EuGH C-340/21 | ✔/○ |
| 13 | Löschprotokoll nur mit Metadaten, ohne Inhaltsdaten | **[B]**; Reichweite bei Personenbezug umstritten | SDM M60.S05/S06 | ✔ |
| 14 | Anbieter einer On-Premise-Lösung ohne Datenzugriff ist weder AV noch Verantwortlicher | **Überwiegend vertreten**, einzelfallabhängig; offen bei Fernzugriff/Telemetrie/Key-Recovery | EDPB 07/2020; DSK OH RAG S. 3 | ✔/◐ |
| 15 | Art. 25 DSGVO bindet Hersteller direkt | **Nein**; DSK fordert Gesetzesänderung | DSK-Entschließung 12.12.2025 | ✔ |
| 16 | Aufbewahrungspflichten gehen vor, sind aber je Datum zu prüfen; Fristen 6/8/10 Jahre | **Gesichert** | Art. 17 Abs. 3 lit. b; § 147 AO, § 257 HGB; OLG Dresden 4 U 1278/21 | ✔/◐ |
| 17 | AI Act Art. 12 gilt für RAG-Protokolle | **Nur bei Hochrisiko-Einsatz**; Fristen auf 02.12.2027 verschoben (Anhang III) | VO (EU) 2024/1689; Omnibus 2026/1744 | ○/◐ |
| 18 | Art. 10 AI Act erfasst RAG-Wissensbasen | **Offen** | Literatur, keine Behördenklärung | ○ |
| 19 | Pauschale Werbeaussagen („garantiert“, „DSGVO-konform“) bergen UWG-/Vertragsrisiko | **Risiko; keine einschlägige Rechtsprechung gefunden** | § 5 UWG; § 434 BGB | ○ |

---

## Anhang A: Korrekturen gegenüber der Vorfassung

| Vorfassung | Befund | Quelle |
|---|---|---|
| „OLG Dresden, 14.12.2021, 4 U 1278/21: Anonymisierung ist ein Minus zur Löschung; zentrale Entscheidung für Crypto-Löschen“ | **Falsch zugeordnet.** Die Entscheidung betrifft Inkasso/Aufbewahrungspflichten. Die „Minus“-Formel stammt aus **OLG Dresden, 03.02.2026 – 4 U 292/25**. Zu Crypto-Shredding enthält keine der Entscheidungen eine Aussage. | dsn-group, 09.04.2026; dejure/rewis/delegedata |
| EDPB-Leitlinien 01/2025 enthalten Aussagen zu Quantencomputing und Algorithmen-Brüchen bei Crypto-Shredding | Die Aussagen stehen in **Leitlinien 02/2025 (Blockchain)**, Rn. 51, 96 | EDPB, Endfassung 07.07.2026 |
| ICO und CNIL betrachten Crypto-Shredding als legitim | **Nicht belegt**; ICO: „beyond use“ für Backups | ICO-Leitfaden; CNIL nicht gefunden |
| BSI TR-02102 empfiehlt kryptografisches Löschen für SSDs | TR-02102 regelt Algorithmen/Schlüssellängen, keine Löschung (○) | – |
| NIST SP 800-88 (ohne Revision) | **Rev. 2 vom 26.09.2025** ersetzt Rev. 1 | NIST CSRC |
| Aufsichtsbehörden Bayern/BW/Berlin tolerieren 30/60/90-Tage-Rotation; § 35 BDSG analog | Keine Primärquelle; § 35 BDSG gilt nur für nicht automatisierte Verarbeitung | § 35 Abs. 1 BDSG; SDM |
| Embeddings „gesichert“ personenbezogen nach EDPB 28/2024; Hamburg stütze „ähnliche Linie“ | Stellungnahme betrifft KI-**Modelle**; Hamburg vertritt für LLM-interne Embeddings die **Gegenposition** | EDPB 28/2024; HmbBfDI 15.07.2024 |
| AG Lörrach: Nachweis durch Löschkonzepte und eidesstattliche Versicherung | In der geprüften Berichterstattung nicht enthalten; Fall betrifft Nachbarn/Videoaufnahmen | ppc.land, 14.04.2025 |
| SDM „Baustein V2.0“ und eigene 5 Mindestinhalte | Baustein 60 **V1.0a** (in SDM V2.0); tatsächlicher Inhalt siehe 4.3 | SDM Baustein 60 |
| EuGH „C-649/17 (Fashion ID)“ | Fashion ID ist **C-40/17**; C-649/17 ist ein Verbraucherrecht-Fall | – |
| BGH VI ZR 10/24 als Löschentscheidung; C-460/20 als „Löschpflicht“ | Mischcharakterisierung; C-460/20 betrifft **Auslistung** | – |
| DSK OH RAG: „durch Crypto-Shredding unbrauchbar gemacht“; „Recht auf Vergessen ... sehr gut anwendbar“ | Crypto-Shredding nicht erwähnt; DSK betont zugleich ungelöste Betroffenenrechte im LLM | DSK OH RAG S. 8, 13 f. |
| HGB 6 Jahre / AO 10 Jahre; § 203 StGB als Aufbewahrungsgrundlage | Seit 2025 8 Jahre für Buchungsbelege; § 203 StGB ist Schweigepflicht | BEG IV |
| AI Act Art. 12: „aller Ereignisse und Ausgaben“ | Nur Hochrisiko; Ereignisprotokolle; Art. 26 Abs. 6 verweist auf Datenschutzrecht | AI Act |
| Tabelle „Gesichert“ für Embeddings, OLG Dresden, BSI | Statusangaben korrigiert (Abschnitt 11) | – |

## Anhang B: Hauptquellen (Primär- und Behördenquellen)

- EDPB, Leitlinien 02/2025 zu Blockchain, v2 (Endfassung 07.07.2026): edpb.europa.eu/documents/guideline/guidelines-022025-on-processing-of-personal-data-through-blockchain_en
- EDPB, Stellungnahme 28/2024 (17.12.2024): edpb.europa.eu/system/files/2024-12/edpb_opinion_202428_ai-models_en.pdf
- EDPB, CEF 2025 Report on the right to erasure (10.02.2026): edpb.europa.eu/system/files/2026-02/edpb_cef-report_2025_right-to-erasure_en.pdf
- EDPB, Leitlinien 01/2025 (Pseudonymisierung): edpb.europa.eu/documents/guideline/guidelines-012025-on-pseudonymisation_en
- DSK, OH RAG V1.0 (Oktober 2025): datenschutzkonferenz-online.de/media/oh/DSK_OH_RAG.pdf (gelesen über datenschutz-berlin.de-Spiegel)
- DSK, Entschließung vom 12.12.2025 „DSGVO-Reform: IT-Hersteller in die Verantwortung nehmen!“
- SDM, Baustein 60 „Löschen und Vernichten“ V1.0a: datenschutz-mv.de (Datenschutzmodell, Bausteine)
- HmbBfDI, Diskussionspapier LLM und personenbezogene Daten (15.07.2024)
- LfDI BW, „Recht auf Löschung: Best Practices“ (aus CEF 2025)
- NIST SP 800-88 Rev. 2 (26.09.2025): csrc.nist.gov/pubs/sp/800/88/r2/final
- § 35 BDSG: gesetze-im-internet.de/bdsg_2018/__35.html
- Sekundärquellen (für ◐-Angaben): dsn-group (OLG Dresden 4 U 292/25, CEF-Bericht), ppc.land (AG Lörrach), gesetze-bayern.de (LG München II, OLG München), dr-bahr.com/delegedata (OLG Dresden 4 U 1278/21), DLA Piper (Digital Omnibus)

**Nicht in die Fassung übernommen:** Anbieter-Blogs, Produktseiten, Scribd, Podcast und KI-Notizen aus dem Anhang der Vorfassung (keine belastbaren Quellen).
