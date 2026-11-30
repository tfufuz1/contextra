#!/usr/bin/env python3
"""CI-Gate (WP-1): Fault-Injection ist Instanzzustand, nie Prozesszustand.

Verbietet unter ``crates/*/src/**`` Deklarationen ``static <NAME>: …Atomic…``, deren Name
``FAIL_``, ``DELAY_``, ``INJECT_``, ``SIMULATE_`` oder ``_ONCE`` enthält. Ausgenommen sind
Verzeichnisse ``tests/`` und Items hinter ``#[cfg(test)]``. Es gibt keine Allow-Liste.

Grenze: Es ist eine Textprüfung. Globale Zustände unter anderen Namen oder in anderen
Typen (``Mutex``, ``OnceLock``) erkennt sie nicht.
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

STATIC = re.compile(r"\bstatic\s+(?:mut\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*:\s*[^=;]*Atomic")
BAD_NAME = re.compile(r"FAIL_|DELAY_|INJECT_|SIMULATE_|_ONCE")
CFG_TEST = re.compile(r"#\[cfg\(test\)\]")
# Kommentare, Strings und Zeichenliterale, damit Klammern darin nicht zählen.
NOISE = re.compile(
    r'//[^\n]*|/\*.*?\*/|r(#*)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'', re.S
)


def blank(match: re.Match[str]) -> str:
    return re.sub(r"[^\n]", " ", match.group(0))


def strip_test_items(code: str) -> str:
    """Leert jedes Item hinter ``#[cfg(test)]`` (bis ``;`` oder passender ``}``)."""
    chars = list(code)
    for m in CFG_TEST.finditer(code):
        depth = 0
        i = m.end()
        while i < len(code):
            c = code[i]
            if c in "{([":
                depth += 1
            elif c in "})]":
                depth -= 1
                if depth == 0 and c == "}":
                    break
            elif c == ";" and depth == 0:
                break
            i += 1
        for j in range(m.start(), min(i + 1, len(code))):
            if chars[j] != "\n":
                chars[j] = " "
    return "".join(chars)


def violations_in(source: str) -> list[tuple[int, str]]:
    code = strip_test_items(NOISE.sub(blank, source))
    return [
        (code.count("\n", 0, m.start()) + 1, m.group(1))
        for m in STATIC.finditer(code)
        if BAD_NAME.search(m.group(1))
    ]


def scan(root: Path) -> list[str]:
    files = sorted(root.glob("crates/*/src/**/*.rs"))
    if not files:
        raise SystemExit(f"Gate-Fehler: keine Quelldateien unter {root}")
    found = []
    for path in files:
        rel = path.relative_to(root)
        if "tests" in rel.parts[3:-1]:
            continue
        for line, name in violations_in(path.read_text(encoding="utf-8")):
            found.append(f"{rel}:{line}: globaler Fault-Zustand `{name}`")
    return found


def self_test() -> None:
    red = [
        "pub static FAIL_APPEND_FOR_TX: std::sync::atomic::AtomicU64 = X;",
        "#[cfg(feature = \"fault-injection\")]\npub static FAIL_SYNC_ONCE: AtomicBool =\n    X;",
        "static DELAY_APPEND_MS: AtomicU64 = X;",
        "fn f() { static INJECT_X: AtomicU32 = X; }",
        "#[cfg(test)]\nmod t { fn a() {} }\nstatic SIMULATE_Y: AtomicBool = X;",
    ]
    green = [
        "static TEMP_FILE_COUNTER: AtomicU64 = X;",
        "#[cfg(test)]\nmod fault { static FAIL_FSYNC: AtomicBool = X; }",
        "// static FAIL_A: AtomicBool = X;",
        "const S: &str = \"static FAIL_A: AtomicBool\";",
        "struct State { fail_next: AtomicU32 }",
    ]
    for src in red:
        assert violations_in(src), f"Selbsttest: nicht erkannt: {src!r}"
    for src in green:
        assert not violations_in(src), f"Selbsttest: falsch erkannt: {src!r}"
    print(f"Selbsttest ok ({len(red)} rot, {len(green)} grün)")


def main(argv: list[str]) -> int:
    if "--self-test" in argv:
        self_test()
        return 0
    root = Path(argv[0]) if argv else Path(__file__).resolve().parent.parent
    found = scan(root)
    for line in found:
        print(line)
    print(f"{len(found)} Verstoß/Verstöße")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
