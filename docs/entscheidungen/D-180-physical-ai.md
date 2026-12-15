# D-180 — Physical AI als Einsatzprofil

**Status:** Angenommen, 2026-12-15 · **Löst ab:** — · **Ergänzt:** `D-171` · **SPEC:** §2, §8

## Kontext
Contextra soll als Langzeitgedächtnis in Robotern laufen. Der Speicherkern ist dafür weit entwickelt, es fehlen Frist, Herkunft, C-Schnittstelle und unbeaufsichtigter Start. Der Entwurf `docs/langfristig/CONTEXTRA_ROBOTIK_GEDAECHTNIS_SPEZIFIKATION_v8.md` beschreibt dagegen ein Vollsystem mit Graph, Bandits, Schlafzyklus und KV-Cache.

## Optionen
- **A: v8 als Ganzes übernehmen.** Verworfen: Ein Dutzend zusätzlicher Crates ohne Messung, der Kern bekäme keine Zeit bis zur Freigabe.
- **B: Eigener Robotik-Fork.** Verworfen: doppelte Pflege des Speicherkerns.
- **C: Ein Kern, Physical AI als Einsatzprofil mit wenigen zusätzlichen Verträgen.** Gewählt.

## Entscheidung
1. Der B2B-OEM-Auftrag bleibt. Physical AI ist ein gleichrangiger Einsatz desselben Kerns.
2. **Freigabe in zwei Stufen (`D-195`):** 1.0 ist der gemessene Kern mit Schlüsselquelle (`D-191`). Frist (`D-186`), Warteschlange (`D-187`), Herkunft und Zeit (`D-188`), Schutz vor automatischer Löschung (`D-189`), Profile (`D-192`) und C-ABI (`D-190`) sind Pflicht für 1.1.
3. **Nach 1.1, je einzeln mit Messung:** Graph im Standardbuild, Habituation, Decay, Verdichtung, Bandits, Drift-Wächter, KV-Cache, Profil `Micro`, Python-Bindings.
4. Contextra liegt **nie** im Regelkreis oder in einer Sicherheitsfunktion und erzeugt keine Steuerbefehle.
5. Die ROS-2-Brücke entsteht in einem **eigenen Repository** auf der C-ABI. Sie hat andere Release-Zyklen und Abhängigkeiten.
6. Die v8 ist Ideenquelle (SPEC-Rang 7). Verbindlich wird ein Teil daraus erst durch Aufnahme in die SPEC.

## Konsequenzen
- Node-Bindings aus `D-171` rücken hinter die C-ABI.
- Produkttexte dürfen adaptive Fähigkeiten nicht als vorhanden nennen.

## Abnahme
SPEC §8.8 ist für 1.1 vollständig erfüllt und belegt.
