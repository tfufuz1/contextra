#!/usr/bin/env bash
# Gibt einen Abschnitt der SPEC (docs/SPEC.md) aus: von der Überschrift <Nr> bis zur nächsten
# Überschrift gleicher oder höherer Ebene.
# Aufruf: tools/cc/spec.sh <Nr> [--head N]   (z. B. tools/cc/spec.sh 5.2 --head 40)

set -euo pipefail

cd "$(dirname "$0")/../.."


usage() {
    echo "Aufruf: tools/cc/spec.sh <Nr> [--head N], z. B. tools/cc/spec.sh 5.2" >&2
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
SPEC=docs/SPEC.md
START=$(grep -n -E "^#+ (§ ?)?${NR_REGEX}\.?( |\$)" "$SPEC" | head -n 1 | cut -d: -f1 || true)
if [ -z "$START" ]; then
    echo "Abschnitt $NR nicht gefunden in $SPEC" >&2
    exit 2
fi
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
