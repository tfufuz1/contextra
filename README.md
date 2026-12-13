<img width="3168" height="1344" alt="CONTEXTRA Banner" src="https://github.com/user-attachments/assets/443fa9d1-7b8f-4ffe-aa61-46e85f5a414a" />

<p align="center"><b>CONTEXTRA</b></p>
<p align="center"><i>Das lokale Gedächtnis für KI-Assistenten: findet, was zählt, und behält Ihre Daten bei sich.</i></p>

---

## Was ist CONTEXTRA?

KI-Assistenten schreiben und formulieren beeindruckend gut. Ihre eigenen Unterlagen, Notizen und Projekte kennen sie jedoch nicht, und nach dem Gespräch ist das Gelernte wieder vergessen. In der Praxis hängt der Nutzen einer KI deshalb an vier Fragen:

* Findet sie **zuverlässig** die richtige Information, auch in großen Beständen?
* Kann sie auf **früheres Wissen** zurückgreifen und dabei Aktuelles von Überholtem unterscheiden?
* Bleiben Ihre Daten **bei Ihnen**, auf Ihrem eigenen Rechner?
* Läuft das Ganze **stabil**, auch bei Störungen und Abstürzen?

CONTEXTRA beantwortet diese Fragen in einem einzigen, kompakten System. Es speichert Ihre Texte geordnet, findet auf Anfrage die passenden Stellen und reicht sie der KI als Grundlage für ihre Antwort weiter. Die Datenhaltung bleibt auch bei Störungen konsistent.

> **Ein Vergleich:** Stellen Sie sich eine Bibliothek mit einem außergewöhnlich guten Bibliothekar vor. Er versteht, was Sie meinen, auch wenn Sie sich ungenau ausdrücken. Er weiß, welche Unterlagen zusammengehören, und verliert auch nach einem Stromausfall kein Blatt. CONTEXTRA ist dieser Bibliothekar für Ihre KI.

> **Projektstand:** CONTEXTRA ist in aktiver Entwicklung. Dieses Dokument beschreibt das verbindliche Zielbild laut Spezifikation ([`docs/SPEC.md`](docs/SPEC.md)). Nicht jede Funktion ist heute schon fertig. Den Arbeitsplan zeigt SPEC §11 ([`docs/spec/05-betrieb-ci-plan.md`](docs/spec/05-betrieb-ci-plan.md)); die Schritte je Baustein stehen in der `PLAN.md` des jeweiligen Crates. Was heute schon im Code steckt, zeigen die Statusspalten E/C/T/M in SPEC §3.1.

### Auf einen Blick

| Bereich | Was es für Sie bedeutet |
|---|---|
| **1. Wissenssuche** | Die KI findet die richtige Information, auch bei Fachbegriffen, langen deutschen Wörtern und verknüpftem Wissen. |
| **2. Gedächtnis für Assistenten** | Wissen bleibt dauerhaft verfügbar, wird aktualisiert und lässt sich nach Stichtag abfragen. |
| **3. Das passende Modell** | Lokale KI-Modelle lassen sich einfach anbinden. Ihre Texte müssen den eigenen Rechner nicht verlassen. |
| **4. Sicherheit und Datenschutz** | Alles läuft lokal. Projekte sind getrennt, Daten lassen sich verschlüsseln und gezielt löschen. |
| **5. Verlässliche Datenhaltung** | Keine verlorenen Änderungen, keine widersprüchlichen Stände, Sicherungen sind möglich. |
| **6. Einlesen und Anbindung** | Texte werden sinnvoll zerlegt, und KI-Programme verbinden sich über einen Standard mit CONTEXTRA. |

---

## 1. Finden statt Suchen: Wissenssuche

<img width="2752" height="1536" alt="Wissenssuche" src="https://github.com/user-attachments/assets/0c24b7b2-7037-42f2-98a0-b439c33c83c7" />

**Das Ziel:** Ihre KI soll auf Anhieb die Informationen finden, die für eine Antwort wirklich zählen, auch wenn der Bestand groß ist und sich ständig ändert.

CONTEXTRA nutzt dafür **drei Suchwege gleichzeitig** und führt die Ergebnisse in **einer gemeinsamen Rangliste** zusammen. Eine Fundstelle, die auf mehreren Wegen überzeugt, steht weiter oben.

### Suche nach Bedeutung

* **Treffer nach Sinn, nicht nach Wortlaut.** Die Frage „Kündigungsfrist bei Lieferverzug“ findet auch Passagen, die andere Formulierungen verwenden.
* **Sparsam im Speicherbedarf.** Die Suchdaten werden platzsparend komprimiert und direkt von der Festplatte gelesen, statt den Arbeitsspeicher zu füllen.
* **Filter wirken während der Suche.** Einschränkungen nach Projekt, Dokumenttyp oder Kategorie greifen von Anfang an und nicht erst danach.
* **Passend zur Hardware.** CONTEXTRA erkennt die Rechenfunktionen Ihres Prozessors (Intel, AMD, ARM) und nutzt die schnellste verfügbare Variante.

> **Hinweis zum Begriff „Mandant“:** Ein Mandant ist ein abgegrenzter Bereich, etwa ein Projekt oder ein Kunde, mit eigenen, strikt getrennten Daten.

### Exakte Begriffe finden, gemacht für Deutsch

* **Fachbegriffe und Kennungen.** Namen, Aktenzeichen und Fachwörter werden zuverlässig gefunden. Titel, Überschriften und Fließtext fließen dabei unterschiedlich stark in die Bewertung ein.
* **Schreibvarianten.** „Straße“ und „Strasse“ führen zum selben Ergebnis.
* **Lange Wörter.** Zusammensetzungen wie „Haftpflichtversicherungsvertrag“ werden zerlegt. So treffen sowohl das ganze Wort als auch einzelne Bestandteile.
* **Keine Wartezeit bei Aktualisierungen.** Suchanfragen sehen stets einen in sich stimmigen Stand, auch wenn gleichzeitig neue Daten eingepflegt werden.

### Zusammenhänge nutzen

* **Verknüpftes Wissen.** Liegt eine Antwort verteilt auf mehrere Dokumente, kann CONTEXTRA optional den Beziehungen zwischen Personen, Verträgen und Themen folgen und das passende Umfeld hinzuholen. Diese Graph-Suche ist in Version 1.0 standardmäßig aus und wird erst eingeschaltet, wenn eine Messung den Nutzen belegt (`D-134`).
* **Ersetzte Fassungen.** Eine neuere Fassung kann eine ältere ablösen. Die Historie bleibt nachvollziehbar.

### Ergebnisse, denen Sie vertrauen können

* **Faire Gewichtung.** Bedeutung, Wortsuche und Zusammenhänge werden so gewichtet, dass ein zufälliger Stichwort-Treffer keine inhaltlich bessere Antwort verdrängt. Die Gewichtung wird an einem eigenen Prüfdatensatz gemessen, bevor sie geändert wird (`D-120`, `D-121`).
* **Einmal laden.** Die vollständigen Texte werden erst für die endgültigen Treffer geladen. Das spart Zeit und Rechenleistung.
* **Ziel für die Geschwindigkeit.** Eine kombinierte Suche über 100 000 Abschnitte soll auf dem Referenzgerät im Median höchstens 2 Millisekunden dauern (ohne die Rechenzeit der KI-Modelle). Das ist ein Ziel, noch kein Messwert (SPEC §10.2).

---

## 2. Ein Gedächtnis für KI-Assistenten

<img width="2752" height="1536" alt="Agenten und Gedächtnis" src="https://github.com/user-attachments/assets/87780e2a-54bb-492f-817b-df9f0d67c1c3" />

**Das Ziel:** Ein KI-Assistent soll sich auf gesichertes Wissen stützen können, das über einzelne Gespräche hinaus erhalten bleibt, und dabei Aktuelles von Überholtem unterscheiden.

### Ablegen, finden, aktualisieren

* **Dauerhaft gespeichert.** Wissen wird in Sammlungen abgelegt und steht in späteren Sitzungen wieder zur Verfügung.
* **Einfache Befehle für den Assistenten.** Über die Anbindung kann ein Assistent Einträge hinzufügen, aktualisieren, abrufen, durchsuchen und löschen.
* **Nachvollziehbare Treffer.** Zu jedem Treffer lässt sich erklären, woher er stammt und warum er so eingeordnet wurde.

### Zeit und Aktualität

* **Stichtage.** Sie können fragen, was heute gilt, aber auch, was zu einem früheren Zeitpunkt galt.
* **Stabile Sicht auf den Bestand.** Eine laufende Suche arbeitet immer auf einem unveränderlichen Stand. Parallele Änderungen stören sie nicht.

---

## 3. Das richtige Modell zur richtigen Zeit

<img width="2752" height="1536" alt="Modellauswahl" src="https://github.com/user-attachments/assets/d792ecc5-2744-4010-b258-f9011030ad81" />

**Das Ziel:** Sie bestimmen, welche KI-Modelle zum Einsatz kommen, und können dabei vollständig lokal bleiben.

### Modelle nach Wahl anbinden

* **Lokal und direkt.** Lokale Modelle werden per **Ollama** oder über eine OpenAI-kompatible Schnittstelle angebunden. Sie übersetzen Texte in durchsuchbare Form. Ein Neusortieren der Treffer (Reranker) ist optional und standardmäßig aus (`D-124`). Ohne Embedding-Dienst arbeitet die Suche mit reiner Volltextsuche weiter.
* **Freie Wahl.** CONTEXTRA ist nicht an einen Anbieter gebunden. Sie entscheiden, welches Modell Sie nutzen.
* **Ohne Fremdanbieter möglich.** Mit lokalen Modellen verlässt kein Text Ihren Rechner.

---

## 4. Vertraulichkeit: Sicherheit und Datenschutz

<img width="2752" height="1536" alt="Sicherheit und Datenschutz" src="https://github.com/user-attachments/assets/2c02271c-171c-4256-92fc-d43a4b98623d" />

**Das Ziel:** Sie können KI nutzen, ohne die Kontrolle über Ihre Daten abzugeben.

### Lokal und getrennt

* **Alles auf Ihrem Rechner.** CONTEXTRA ist kein Online-Dienst und braucht keinen Server. Die Verbindung zu KI-Programmen läuft ausschließlich lokal, ohne offene Netzwerk-Ports.
* **Saubere Trennung.** Projekte, Kunden oder Arbeitsbereiche liegen in getrennten Datenräumen und vermischen sich nicht.
* **Optionale Verschlüsselung.** Auf Wunsch werden lokal gespeicherte Daten mit moderner Verschlüsselung (AES-256) geschützt.

### Ehrliches Löschen

* **Entfernen:** Ein Dokument wird nach `Gated` (G1) sofort aus allen Suchwegen ausgeblendet.
* **Physisch bereinigen (`Purged`):** `contextra delete` und `Contextra::delete_source` entfernen das Dokument samt früheren Versionen aus MemTable, SSTables, WAL sowie Vektor-/Text-Segmenten. Kann `Purged` nicht erreicht werden, wird ein Fehler (`OutcomeUnknown`) gemeldet – nie ein stiller Erfolg.
* **Nachweis ohne Klartext:** `contextra delete X --report bericht.json` schreibt einen Nachweis mit Quellen-Hash, Stufe, Zählern und Zeitstempel; `contextra verify-erased <quelle-oder-bytefolge> --data-dir <pfad> --json` prüft `data_dir` byteweise (`Exit 7` bei Treffern).
* **Gemessene Dauer (Release, 1.000 gelöschte Abschnitte):**

| Korpusgröße | Dauer (`Purged`) | Speicherspitze (`VmHWM`) |
| --- | --- | --- |
| 10.000 Abschnitte | 1,35 s | 23,7 MiB |
| 100.000 Abschnitte | 35,21 s | 178,4 MiB |

* **Klare Grenzen:** Garantie gilt für die Dateien im `data_dir`, nicht für Sicherungen oder Dateisystem-Snapshots (z. B. ZFS, btrfs, APFS, externe Backups), SSD-Wear-Leveling, OS-Auslagerungsdateien oder Key-Shredding. Eine rechtliche Prüfung ersetzt das nicht.

---

## 5. Verlässlich im Dauerbetrieb: Datenhaltung

<img width="2752" height="1536" alt="Datenhaltung" src="https://github.com/user-attachments/assets/4ac5cdb6-b731-4653-af1c-4435c670a7fc" />

**Das Ziel:** Ihre Daten bleiben vollständig und widerspruchsfrei, auch bei Stromausfall, Absturz oder gleichzeitigen Zugriffen.

### Absturzsichere Datenhaltung

* **Erst protokollieren, dann bestätigen.** Jede Änderung wird zuerst in einem Protokoll gesichert. Nach einem Absturz stellt CONTEXTRA den letzten gültigen Stand automatisch wieder her.
* **Gezielt getestet.** Abstürze werden im Test an vielen Stellen künstlich ausgelöst, um das Verhalten zu prüfen.
* **Keine Überschneidungen.** Ein Dateisperre-Mechanismus verhindert, dass zwei Programme dieselben Daten gleichzeitig verändern.

### Gleichzeitiger Zugriff ohne Überraschungen

* **Parallel arbeiten.** Mehrere Zugriffe laufen gleichzeitig, ohne dass jemand fremde Änderungen überschreibt oder widersprüchliche Stände sieht.
* **Ein Stand für alle Suchwege.** Bedeutungs-, Wort- und Netzsuche zeigen immer denselben, in sich stimmigen Zustand.

### Sicherungen und Wiederherstellung

* **Konsistente Sicherungen.** Sie können Ihren Wissensstand sichern und bei Bedarf dorthin zurückkehren.
* **Automatischer Wiederaufbau.** Nach einer Wiederherstellung werden die Suchindizes selbstständig neu aufgebaut.

---

## 6. Vom Dokument zur Antwort: Einlesen und Anbindung

<img width="2752" height="1536" alt="Einlesen und Anbindung" src="https://github.com/user-attachments/assets/18e529ac-5458-4d62-8dcb-48c962df873c" />

**Das Ziel:** Ihr vorhandenes Wissen wird ohne großen Aufwand erschlossen, und Ihre KI-Programme lassen sich einfach anbinden.

### Texte sauber einlesen

* **Text, Markdown und Code.** Diese Dateien werden eingelesen und in sinnvolle, passend große Abschnitte zerlegt. Die Grenzen richten sich nach Absätzen und Überschriften.
* **Erhaltene Struktur.** Gliederung und Codeblöcke bleiben erkennbar.

### Einfach anbinden

* **MCP-Server.** Ein lokaler Server verbindet CONTEXTRA über einen verbreiteten Standard mit KI-Assistenten und Entwicklungsumgebungen. Er läuft ohne Netzwerkzugang über Standard-Ein-/Ausgabe.
* **Programmbibliothek.** Für Entwickler steht CONTEXTRA als Rust-Bibliothek zum Einbau in eigene Software bereit.

### Qualität wird gemessen

* **Messung statt Behauptung.** Suchqualität und Geschwindigkeit werden mit Vergleichstests gemessen. Eine vollständige, belastbare Gesamtmessung auf dem Referenzgerät gibt es noch nicht. Sie ist im Arbeitsplan als Paket `F4.1` vorgesehen. Bis dahin sind alle Zahlen in SPEC §10.2 Ziele, keine Messwerte (`D-107`).

---

## Zusammenfassung

CONTEXTRA ist ein Baustein, der KI-Assistenten ein verlässliches, lokales Gedächtnis gibt:

* **Treffsicher:** Die richtige Information zur richtigen Frage, auch bei deutschem Fachvokabular und verteiltem Wissen.
* **Aktuell:** Neue Fassungen lösen alte ab, und Stichtage bleiben abfragbar.
* **Lokal:** Ihre Daten bleiben auf Ihrem Rechner.
* **Offen:** Lokale Modelle und KI-Programme lassen sich frei anbinden.
* **Robust:** Konsistente Daten auch nach Abstürzen.
* **Ehrlich:** Es verspricht nur, was es einhalten kann.

<p align="center"><sub>Lizenz laut Projektdatei: MIT oder Apache-2.0 · Technische Details: <a href="docs/SPEC.md">docs/SPEC.md</a></sub></p>
