#!/usr/bin/env bash
# Sucht eine Kennung (ST-xx, D-xx, E-xx, PA-xx, SV-xx ...) in SPEC, Register und Backlog,
# ersatzweise in Code und Tests.
# Ausgabe: datei:zeile:Trefferzeile, je Datei höchstens 10 Treffer, Zeilen auf 600 Zeichen gekürzt.
# Aufruf: tools/cc/lookup.sh <ID>

set -euo pipefail

cd "$(dirname "$0")/../.."

if [ "$#" -ne 1 ]; then
    echo "Aufruf: tools/cc/lookup.sh <ID>, z. B. tools/cc/lookup.sh ST-31" >&2
    exit 2
fi

ID="$1"
if ! [[ "$ID" =~ ^[A-Za-z]+-[0-9A-Za-z]+$ ]]; then
    echo "Ungültige Kennung: $ID (erwartet z. B. ST-31, D-34, E-34, PA-07)" >&2
    exit 2
fi

DATEIEN=(docs/SPEC.md docs/ENTSCHEIDUNGEN.md docs/entscheidungen/*.md BACKLOG.md ./*/*/BACKLOG.md)
gefunden=0

for datei in "${DATEIEN[@]}"; do
    # -w: ganze Kennung (D-34 nicht in D-341); -F: wörtlich; -m 10: höchstens 10 Treffer.
    treffer=$(rg -n -w -F -m 10 -- "$ID" "$datei" 2>/dev/null || true)
    [ -n "$treffer" ] || continue
    gefunden=1
    anzahl=$(rg -c -w -F -- "$ID" "$datei" || true)
    # Zeilen kürzen (600 Zeichen, UTF-8 sicher) und Dateinamen voranstellen.
    echo "$treffer" | LC_ALL=C.UTF-8 sed -E "s|^([0-9]+:)|$datei:\1|; s|^(.{600}).*|\1|"
    if [ "${anzahl:-0}" -gt 10 ]; then
        echo "… $datei: $anzahl Treffer insgesamt, nur die ersten 10 gezeigt"
    fi
done

if [ "$gefunden" -eq 0 ]; then
    echo "Keine Treffer in der Doku, suche im Code:" >&2
    rg -n -w -F -m 3 -- "$ID" crates tests | cut -c1-300 | head -n 20 | grep . || {
        echo "Keine Treffer für $ID" >&2
        exit 1
    }
fi

echo "Hinweis: Abschnitt gezielt lesen mit sed -n a,bp <datei>"
