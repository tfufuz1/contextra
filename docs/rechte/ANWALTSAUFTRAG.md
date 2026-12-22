# Anwaltsauftrag — Urheberrecht, Lizenz und Governance (`WP-G`)

> **Status (2026-12-22):** Entwurf zur Beauftragung einer Fachkanzlei für IT-/Open-Source-Recht. Die Umstellung auf AGPLv3 plus kommerzielle Lizenz ist auf Anweisung des Besitzers erfolgt; **keine kommerzielle Lizenz verkaufen, bevor das Gutachten vorliegt.**

## Anlagen

- [`AUTOREN_INVENTAR.md`](AUTOREN_INVENTAR.md) — vollständige Aufschlüsselung aller Commit-Identitäten aus `git log` (inkl. `google-labs-jules[bot]`, `Claude` über vier E-Mail-Adressen, `github-actions[bot]`, `*-agent`-Identitäten).
- [`CLA-ENTWURF.md`](CLA-ENTWURF.md) — Entwurf eines Individual-/Entity-CLA.
- `Cargo.toml`, `LICENSE`, `COMMERCIAL.md`, `deny.toml` — aktueller Lizenzstand (`AGPL-3.0-only OR LicenseRef-Contextra-Commercial`; bis 2026-12-22 `MIT OR Apache-2.0`).

## Fragenkatalog (6 Kernfragen aus Gutachten 10.6 + Zusatzfrage Agentenanbieter)

1. **Schutzfähigkeit & Rechtekette bei KI-unterstützter Entwicklung:**
   Welcher Anteil des Codes ist unter deutschem (§ 2 UrhG) bzw. europäischem/US-amerikanischem Recht urheberrechtlich schutzfähig, und wie ist die Rechtekette zu bewerten, da der menschliche Anteil an den `tfufuz1`-Commits derzeit nicht quantifiziert ist (`U`)?
2. **Umstellung von `MIT OR Apache-2.0` auf Dual-Licensing (`AGPLv3 + kommerzielle OEM-Lizenz`):**
   Welche Wirkung hat die am 2026-12-22 erfolgte Lizenzänderung auf bereits veröffentlichte Commits/Releases (AGPL ist nicht rückwirkend)? Welche Hinweise/Übergangsvermerke sind erforderlich?
3. **Fremd- und Bot-Identitäten im Commit-Verlauf:**
   Welche rechtliche Bedeutung haben die in `AUTOREN_INVENTAR.md` erfassten Nicht-`tfufuz1`-Commits (u. a. `google-labs-jules[bot]`, `Claude`, `github-actions[bot]`, `trulli-agent`, `kaiser-agent`, `me11ns`, `tfufu-agent`, weitere `*-agent`-Identitäten)? Müssen Teile isoliert, bestätigt oder neu geschrieben werden?
4. **CLA-Gestaltung nach deutschem Recht (§§ 29, 31 UrhG):**
   Reicht die im `CLA-ENTWURF.md` formulierte weitreichende Nutzungsrechtseinräumung (mit Relizenzierungsrecht) für ein Dual-Licensing-Modell rechtssicher aus, oder sind Änderungen (z. B. Zweckübertragungsregel, Vergütungsregelungen, Entity-CLA) notwendig?
5. **Lizenz-Compliance der Abhängigkeiten (`cargo deny`):**
   Stehen alle Drittabhängigkeiten (insbesondere im Hinblick auf AGPLv3-Kompatibilität und kommerzielle OEM-Lizenzen) mit dem Zielmodell im Einklang? *(Technischer `cargo deny`-Lauf erfolgt als gesonderte Zuarbeit.)*
6. **Außenkommunikation, DSGVO-/CRA-Aussagen und Haftung:**
   Welche Formulierungen für „verifizierbares physisches Löschen“ (vgl. Garantiegrenze `docs/SPEC.md` §9.2) und Pre-1.0-Status (`docs/CLAIMS.md` `C-01`) sind zulässig, ohne unzulässige Zusicherungen oder Haftungsrisiken zu erzeugen?
7. **Zusatzfrage — Nutzungsbedingungen der Agentenanbieter (Google Jules, Anthropic):**
   Sichern die jeweils geltenden Nutzungsbedingungen von **Google (Jules)** und **Anthropic (Claude)** die uneingeschränkte kommerzielle Verwertung und Relizenzierung (inkl. Dual-Licensing AGPLv3 + OEM) der generierten Code-Ausgaben zu? Gibt es Einschränkungen oder Offenlegungspflichten?

## Beleg nach Auftragserteilung

*(Nach Versand hier Datum, Kanzlei und Vorgangsnummer eintragen.)*
