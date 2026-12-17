#!/usr/bin/env python3
"""Gate: jede versionierte pyproject.toml ist gültiges TOML (B-809).

Cargo prüft seine eigenen Manifeste, eine kaputte pyproject.toml (z. B. mit
doppeltem Schlüssel) fiele sonst erst beim Bau des Wheels auf.
"""

import subprocess
import sys
import tomllib
from pathlib import Path


def fehler_in(text: str) -> str | None:
    try:
        tomllib.loads(text)
    except tomllib.TOMLDecodeError as e:
        return str(e)
    return None


def self_test() -> int:
    gut = '[project.scripts]\na = "x:main"\n'
    schlecht = '[project.scripts]\na = "x:main"\na = "x:main"\n'
    if fehler_in(gut) is not None or fehler_in(schlecht) is None:
        print("check_toml_syntax: Selbsttest FEHLGESCHLAGEN", file=sys.stderr)
        return 1
    print("check_toml_syntax: Selbsttest ok")
    return 0


def main() -> int:
    if "--self-test" in sys.argv[1:]:
        return self_test()
    root = Path(__file__).resolve().parents[2]
    liste = subprocess.run(
        ["git", "ls-files", "-z", "*pyproject.toml"],
        cwd=root, check=True, capture_output=True, text=True,
    ).stdout
    dateien = [d for d in liste.split("\0") if d]
    if not dateien:
        print("check_toml_syntax: keine pyproject.toml gefunden", file=sys.stderr)
        return 1
    rot = 0
    for datei in dateien:
        fehler = fehler_in((root / datei).read_text(encoding="utf-8"))
        if fehler is not None:
            print(f"{datei}: {fehler}", file=sys.stderr)
            rot = 1
    if rot == 0:
        print(f"check_toml_syntax: {len(dateien)} Datei(en) ok")
    return rot


if __name__ == "__main__":
    sys.exit(main())
