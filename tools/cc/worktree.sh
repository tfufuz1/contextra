#!/usr/bin/env bash
# Eigener Arbeitsbaum je Auftrag (D-228).
#   tools/cc/worktree.sh neu <name>      legt ../contextra-wt/<name> auf Branch wt/<name> an
#   tools/cc/worktree.sh fertig <name>   übernimmt den geprüften Branch als Fast-Forward nach main
#   tools/cc/worktree.sh weg <name>      entfernt den Arbeitsbaum eines übernommenen Branches
#   tools/cc/worktree.sh liste
set -euo pipefail

HAUPT=$(git rev-parse --path-format=absolute --git-common-dir)
HAUPT="${HAUPT%/.git}"
WURZEL="$(dirname "$HAUPT")/$(basename "$HAUPT")-wt"
MIN_FREI_GB="${WT_MIN_FREI_GB:-20}"

fehler() { echo "worktree: $*" >&2; exit 1; }

aktion="${1:-liste}"
name="${2:-}"
if [ "$aktion" != liste ]; then
    [[ "$name" =~ ^[a-z0-9][a-z0-9-]*$ ]] || fehler "Name fehlt oder enthält mehr als a-z, 0-9 und -"
fi
baum="$WURZEL/$name"
branch="wt/$name"

case "$aktion" in
    neu)
        frei=$(df --output=avail -BG "$HAUPT" | tail -1 | tr -dc 0-9)
        [ "$frei" -ge "$MIN_FREI_GB" ] || fehler "nur $frei GB frei, ein weiteres target/ braucht Platz (Grenze $MIN_FREI_GB)"
        mkdir -p "$WURZEL"
        git -C "$HAUPT" worktree add -b "$branch" "$baum" main
        ;;
    fertig)
        [ -d "$baum" ] || fehler "$baum fehlt"
        [ -z "$(git -C "$baum" status --porcelain)" ] || fehler "$baum hat uncommittete Änderungen"
        [ "$(git -C "$HAUPT" symbolic-ref --short HEAD)" = main ] || fehler "Hauptverzeichnis steht nicht auf main"
        git -C "$HAUPT" merge-base --is-ancestor main "$branch" \
            || fehler "main ist weiter: im Arbeitsbaum 'git rebase main', erneut prüfen, dann wiederholen"
        # Fremde uncommittete Änderungen an denselben Dateien lässt Git den Schritt abbrechen.
        git -C "$HAUPT" merge --ff-only "$branch"
        ;;
    weg)
        git -C "$HAUPT" merge-base --is-ancestor "$branch" main || fehler "$branch ist nicht in main"
        # Ohne --force: Git verweigert bei uncommitteten Dateien.
        git -C "$HAUPT" worktree remove "$baum"
        git -C "$HAUPT" branch -d "$branch"
        ;;
    liste)
        git -C "$HAUPT" worktree list
        du -sh "$WURZEL"/*/target 2>/dev/null || true
        ;;
    *) fehler "unbekannte Aktion $aktion" ;;
esac
