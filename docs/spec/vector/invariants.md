---
title: "Vector-Invarianten"
kind: spec
status: normativ
source: MSA v2.0 §7.2/§7.3; Vector-Spezifikation §3
---

| Invariante | Aussage |
| --- | --- |
| INV-VEC-ATOMIC-1 | Nach jedem Crash existiert am Zielpfad entweder die vollständig alte oder die vollständig neue, valide Generation, nie ein Mischzustand. |
| INV-VEC-FSYNC-1 | Jeder Fehler aus `fsync`, `rename` oder Verzeichnis-Sync wird propagiert. Nach einem fsync-Fehler verweigert der Index weitere Saves (Poisoned) bis zum Neuladen. |
| INV-VEC-INTEGRITY-1 | Jedes Byte einer persistierten Datei ist durch eine Prüfsumme abgedeckt. Jeder Einzelbit-Flip wird im Modus `Verify::Full` erkannt. |
| INV-VEC-NOPANIC-1 | Kein Pfad aus Eingabedaten (Datei, API-Argumente) kann panicken oder abort auslösen (außer externer SIGBUS-Fall, siehe WP-VEC-04, der dokumentiert und per Modus vermeidbar ist). |
| INV-VEC-LOCK-1 | Lock-Reihenfolge ist im Code kodiert und in Debug-Builds geprüft, nicht nur kommentiert. |
| INV-VEC-NOAWAIT-1 | Kein Lock-Guard lebt über einen `.await`, auch nicht in Tests. |
| INV-VEC-AUTARK-1 | `cargo check -p contextra-vector --no-default-features --features std` baut ohne Workspace-Crates. |
| INV-VEC-REPAIR-1 | Eine unterbrochene Graphmutation markiert den Index als `needs_repair`; Lesen/Schreiben liefern `VecError::Poisoned`, bis `repair()` oder Neuladen erfolgt. |

| INV-VEC-ZEROIZE-1 | Gelöschte Vektoren werden im RAM sofort genullt. |

Entscheidungen zum Vector stehen als DEC-010, DEC-012 bis DEC-015 und DEC-033 im Register.
