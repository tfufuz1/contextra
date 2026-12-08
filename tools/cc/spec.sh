#!/usr/bin/env bash
# Gibt einen Abschnitt der SPEC (docs/spec/*.md) aus: von der Überschrift <Nr> bis zur nächsten
# Überschrift gleicher oder höherer Ebene.
# Aufruf: tools/cc/spec.sh <Nr> [--head N]   (z. B. tools/cc/spec.sh 6.9 --head 40)

set -euo pipefail

cd "$(dirname "$0")/../.."


usage() {
    echo "Aufruf: tools/cc/spec.sh <Nr> [--head N], z. B. tools/cc/spec.sh 6.9" >&2
    exit 2
}

[ "$#" -ge 1 ] || usage
NR="$1"
shift

KOPF=""
if [ "$#" -gt 0 ]; then
    [ "$1" = "--head" ] && [ "$#" -eq 2 ] || usage
    [[ "$2" =~ ^[0-9]+$ ]] || usage
    KOPF="$2"
fi

if ! [[ "$NR" =~ ^[0-9]+(\.[0-9]+)*$ ]]; then
    usage
fi

# Nummer als wörtliches Muster: Punkte sind in der Nummer literal.
NR_REGEX=${NR//./\\.}

# Erste Überschrift mit dieser Nummer, z. B. "## 5. " oder "### 5.3 ".
# Die SPEC ist auf docs/spec/*.md verteilt; die erste Datei mit der Überschrift gewinnt.
TREFFER=$(grep -n -E "^#+ ${NR_REGEX}\.?( |\$)" docs/spec/*.md | head -n 1 || true)
if [ -z "$TREFFER" ]; then
    echo "Abschnitt $NR nicht gefunden in docs/spec/*.md" >&2
    exit 2
fi
SPEC=${TREFFER%%:*}
START=$(echo "$TREFFER" | cut -d: -f2)
echo "== $SPEC:$START" >&2

# Ebene der Überschrift = Anzahl der #.
EBENE=$(sed -n "${START}p" "$SPEC" | grep -o -E '^#+' | tr -d '\n' | wc -c)

ausgabe=$(awk -v s="$START" -v L="$EBENE" '
    NR > s && /^#+ / {
        match($0, /^#+/)
        if (RLENGTH <= L) exit
    }
    NR >= s { print }
' "$SPEC")

if [ -n "$KOPF" ]; then
    echo "$ausgabe" | head -n "$KOPF"
else
    echo "$ausgabe"
fi
