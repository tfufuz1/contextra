#!/usr/bin/env python3
"""Bildet den Rust-Code des Repositories als eigenständiges Kontextdokument ab.

Gedacht für Leser ohne Zugriff auf den Quellcode (Menschen, Chat-Sitzungen,
externe Reviews). Drei Ebenen:

  api         nur die öffentliche Schnittstelle (`pub`), ohne Funktionsrümpfe
  signaturen  alles, auch Privates: Typen, Felder, Konstanten, Traits, Impls,
              Re-Exports, Makros, Doku-Kommentare; nur Funktionsrümpfe fehlen
  voll        der gesamte Quelltext wörtlich, samt Cargo.toml

Der Extraktor übernimmt den Quelltext und blendet aus, statt einzelne
Deklarationsarten einzusammeln. So fällt nichts weg, was er nicht kennt.

Beispiele:
  code_context.py                                  alle Crates, Signaturen
  code_context.py --ebene api -c contextra-ports   öffentliche API eines Crates
  code_context.py --ebene voll --aufteilen         gesamter Code, Datei je Crate
  code_context.py -c contextra-store --stdout      auf die Standardausgabe
  code_context.py --liste                          verfügbare Crates

Nur Standardbibliothek, liest ausschließlich. Ausgabe nach target/reports/ (D-119).
"""
from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_OUT = Path("target/reports/kontext")
LEVELS = ("api", "signaturen", "voll")
ELIDED = "{ … }"

_CHAR = re.compile(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]{1,8}\}|.)|[^\\'\n])'")
_RAW = re.compile(r'[bc]?r(#*)"')
_TEST_ATTR = re.compile(
    r"#\[\s*(?:cfg\(\s*(?:test|all\(\s*test\b[^\]]*)\s*\)|(?:\w+::)*test\b[^\]]*)\s*\]"
)
_VIS = re.compile(r"pub\b(?:\s*\([^)]*\))?\s*")
_FN = re.compile(
    r'(?:default\s+)?(?:const\s+)?(?:async\s+)?(?:(?:unsafe|safe)\s+)?'
    r'(?:extern\s*(?:"[^"]*"\s*)?)?fn\b'
)
_BLOCK = re.compile(r'(?:unsafe\s+)?(?:(impl|trait|mod)\b|(extern)\s*(?:"[^"]*")?\s*(?=\{))')
_TO_SEMI = re.compile(r"(?:use|const|static|type|let|extern\s+crate)\b")


def mask(src: str) -> str:
    """Kommentare und Literal-Inhalte durch Leerzeichen ersetzen, Positionen bleiben gleich."""
    out = list(src)
    n = len(src)

    def blank(a: int, b: int) -> None:
        for k in range(a, min(b, n)):
            if out[k] != "\n":
                out[k] = " "

    i = 0
    while i < n:
        c = src[i]
        if c == "/" and src.startswith("//", i):
            j = src.find("\n", i)
            j = n if j < 0 else j
            blank(i, j)
            i = j
            continue
        if c == "/" and src.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if src.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif src.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            blank(i, j)
            i = j
            continue
        word_before = i > 0 and (src[i - 1].isalnum() or src[i - 1] == "_")
        if c in "rbc" and not word_before:
            m = _RAW.match(src, i)
            if m:
                end = '"' + m.group(1)
                j = src.find(end, m.end())
                j = n if j < 0 else j
                blank(m.end(), j)
                i = j + len(end)
                continue
        if c == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            blank(i + 1, j)
            i = j + 1
            continue
        if c == "'":
            m = _CHAR.match(src, i)
            if m:
                blank(m.start() + 1, m.end() - 1)
                i = m.end()
                continue
        i += 1
    return "".join(out)


@dataclass
class Item:
    start: int          # inklusive vorangehender Kommentare und Attribute
    head: int           # erstes Zeichen nach den Attributen
    body: int | None    # Position der öffnenden Rumpfklammer, falls vorhanden
    end: int            # exklusiv
    kind: str           # fn, impl, trait, mod, extern, sonst
    attrs: str


def _skip_group(code: str, i: int, end: int) -> int:
    """i zeigt auf eine öffnende Klammer; liefert die Position hinter ihrem Gegenstück."""
    depth = 0
    while i < end:
        c = code[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    return end


def _find(code: str, i: int, end: int, stops: str) -> int:
    """Erstes Zeichen aus `stops` außerhalb aller Klammergruppen."""
    while i < end:
        c = code[i]
        if c in stops:
            return i
        if c in "([{":
            i = _skip_group(code, i, end)
        else:
            i += 1
    return end


def split_items(code: str, begin: int, end: int) -> list[Item]:
    items: list[Item] = []
    i = start = begin
    while True:
        while i < end and code[i].isspace():
            i += 1
        if i >= end:
            break
        attrs: list[str] = []
        while i < end and code[i] == "#":
            j = code.find("[", i, end)
            if j < 0:
                break
            k = _skip_group(code, j, end)
            if code.startswith("#!", i):  # inneres Attribut: eigenständig
                items.append(Item(start, i, None, k, "sonst", ""))
                start = k
            else:
                attrs.append(code[i:k])
            i = k
            while i < end and code[i].isspace():
                i += 1
        if i >= end:
            break
        head = i
        vis = _VIS.match(code, i, end)
        p = vis.end() if vis else i
        body = None
        if _FN.match(code, p, end):
            kind = "fn"
            h = _find(code, p, end, "{;")
            if h < end and code[h] == "{":
                body, stop = h, _skip_group(code, h, end)
            else:
                stop = h + 1
        elif (m := _BLOCK.match(code, p, end)):
            kind = m.group(1) or m.group(2)
            h = _find(code, p, end, "{;")
            if h < end and code[h] == "{":
                body, stop = h, _skip_group(code, h, end)
            else:
                stop = h + 1
        elif _TO_SEMI.match(code, p, end):
            kind = "sonst"
            stop = _find(code, p, end, ";") + 1
        else:  # struct, enum, union, macro_rules!, Makroaufrufe
            kind = "sonst"
            h = _find(code, p, end, "{;")
            stop = _skip_group(code, h, end) if h < end and code[h] == "{" else h + 1
        stop = min(stop, end)
        items.append(Item(start, head, body, stop, kind, " ".join(attrs)))
        i = start = stop
    if start < end:
        items.append(Item(start, end, None, end, "rest", ""))
    return items


_API_KEEP = re.compile(r"pub\s+(?!\()|macro_rules!")


def skeleton(src: str, *, api: bool, tests: bool) -> str:
    """Quelltext ohne Funktionsrümpfe; bei `api` zusätzlich ohne nicht-öffentliche Items."""
    code = mask(src)

    def render(begin: int, end: int, scope: str) -> str:
        out: list[str] = []
        for it in split_items(code, begin, end):
            if it.kind == "rest":
                if not api:
                    out.append(src[it.start:it.end])
                continue
            if not tests and _TEST_ATTR.search(it.attrs):
                continue
            head_code = code[it.head:it.end]
            public = bool(_API_KEEP.match(head_code))
            if api:
                if code.startswith("#!", it.head):
                    continue
                exported = "macro_export" in it.attrs
                inherent_member = scope in ("impl", "mod") and not public
                if it.kind not in ("impl", "extern") and scope not in ("trait", "trait-impl"):
                    if inherent_member or not (public or exported):
                        continue
                if head_code.startswith("macro_rules!") and not exported:
                    continue
            if it.kind == "fn":
                if it.body is None:
                    out.append(src[it.start:it.end])
                else:
                    out.append(src[it.start:it.body] + ELIDED)
            elif it.kind in ("impl", "trait", "mod", "extern") and it.body is not None:
                inner_scope = it.kind
                if it.kind == "impl":
                    header = re.sub(r"for\s*<[^>]*>", "", code[it.head:it.body])
                    if re.search(r"\bfor\b", header):
                        inner_scope = "trait-impl"
                inner = render(it.body + 1, it.end - 1, inner_scope)
                if api and it.kind == "impl" and inner_scope == "impl" and not inner.strip():
                    continue
                out.append(src[it.start:it.body + 1] + inner + "}")
            else:
                out.append(src[it.start:it.end])
        return "".join(out)

    text = render(0, len(src), "mod")
    return re.sub(r"\n(?:[ \t]*\n){2,}", "\n\n", text).strip()


def strip_doc_comments(text: str) -> str:
    return "\n".join(
        line for line in text.splitlines() if not line.lstrip().startswith(("///", "//!"))
    )


@dataclass
class Crate:
    name: str
    path: Path          # relativ zur Wurzel
    manifest: dict
    files: list[Path] = field(default_factory=list)


def repo_files(root: Path) -> list[Path]:
    try:
        raw = subprocess.run(
            ["git", "-C", str(root), "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
            check=True, capture_output=True,
        ).stdout
        paths = [Path(p) for p in raw.decode().split("\0") if p]
    except (OSError, subprocess.CalledProcessError):
        paths = []
        for base, dirs, names in os.walk(root):
            dirs[:] = [d for d in dirs if d not in {".git", "target"}]
            paths += [Path(base, n).relative_to(root) for n in names]
    return sorted(p for p in paths if (root / p).is_file())


def _is_test_path(rel: Path) -> bool:
    parts = rel.parts
    stem = rel.stem
    return (
        any(p in {"tests", "benches", "examples", "fuzz"} for p in parts[:-1])
        or stem in {"tests", "test"}
        or stem.endswith(("_test", "_tests"))
    )


def discover(root: Path, tests: bool) -> list[Crate]:
    files = repo_files(root)
    crates: dict[Path, Crate] = {}
    for p in files:
        if p.name != "Cargo.toml" or p.parts[0] in {"evidence", "target"}:
            continue
        manifest = tomllib.loads((root / p).read_text(encoding="utf-8"))
        name = manifest.get("package", {}).get("name")
        if name:
            crates[p.parent] = Crate(name, p.parent, manifest)
    for p in files:
        if p.suffix != ".rs":
            continue
        owner = next((d for d in p.parents if d in crates), None)
        if owner is None:
            continue
        # Testpfade relativ zum Crate beurteilen: `tests/arch` ist selbst ein Crate.
        if not tests and _is_test_path(p.relative_to(owner)):
            continue
        crates[owner].files.append(p)
    return sorted(
        (c for c in crates.values() if c.files),
        key=lambda c: (c.path.parts[:1] != ("crates",), c.name),
    )


def select(crates: list[Crate], wanted: list[str]) -> list[Crate]:
    if not wanted:
        return crates
    by_name = {c.name: c for c in crates}
    chosen = []
    for w in wanted:
        hit = by_name.get(w) or by_name.get(f"contextra-{w}")
        if hit is None:
            raise SystemExit(f"Unbekanntes Crate {w!r}. Vorhanden: {', '.join(sorted(by_name))}")
        chosen.append(hit)
    return chosen


def _fence(text: str) -> str:
    longest = max((len(m) for m in re.findall(r"`+", text)), default=0)
    return "`" * max(3, longest + 1)


def _block(lang: str, text: str) -> str:
    f = _fence(text)
    return f"{f}{lang}\n{text.rstrip()}\n{f}\n"


def render_crate(root: Path, crate: Crate, level: str, tests: bool, docs: bool) -> str:
    pkg = crate.manifest.get("package", {})
    deps = sorted(crate.manifest.get("dependencies", {}))
    feats = sorted(crate.manifest.get("features", {}))
    out = [f"# Crate `{crate.name}`\n", f"- Pfad: `{crate.path.as_posix()}`"]
    if isinstance(pkg.get("description"), str):
        out.append(f"- Beschreibung: {pkg['description']}")
    out.append(f"- Abhängigkeiten: {', '.join(f'`{d}`' for d in deps) or 'keine'}")
    out.append(f"- Features: {', '.join(f'`{f}`' for f in feats) or 'keine'}")
    out.append(f"- Dateien: {len(crate.files)}\n")
    if level == "voll":
        manifest = (root / crate.path / "Cargo.toml").read_text(encoding="utf-8")
        out += [f"## `{(crate.path / 'Cargo.toml').as_posix()}`\n", _block("toml", manifest)]
    empty = []
    for rel in crate.files:
        src = (root / rel).read_text(encoding="utf-8")
        if level == "voll":
            body = src
        else:
            body = skeleton(src, api=level == "api", tests=tests)
        if not docs:
            body = strip_doc_comments(body)
        if not body.strip():
            empty.append(rel)
            continue
        lines = src.count("\n")
        out += [f"## `{rel.as_posix()}` ({lines} Zeilen)\n", _block("rust", body)]
    if empty:
        out.append("## Dateien ohne Inhalt auf dieser Ebene\n")
        out += [f"- `{p.as_posix()}`" for p in empty]
    return "\n".join(out) + "\n"


def header(root: Path, crates: list[Crate], level: str, tests: bool) -> str:
    def git(*args: str) -> str:
        r = subprocess.run(["git", "-C", str(root), *args], capture_output=True, text=True)
        return r.stdout.strip() if r.returncode == 0 else ""

    commit = git("rev-parse", "HEAD") or "unbekannt"
    dirty = " + nicht committete Änderungen" if git("status", "--porcelain") else ""
    meaning = {
        "api": "Nur öffentliche Items. Funktionsrümpfe sind durch `{ … }` ersetzt.",
        "signaturen": "Alle Items, auch private. Nur Funktionsrümpfe sind durch `{ … }` ersetzt.",
        "voll": "Gesamter Quelltext, wörtlich.",
    }[level]
    out = [
        f"# Code-Kontext (Ebene `{level}`)\n",
        f"- Stand: `{commit}`{dirty}",
        f"- Inhalt: {meaning}",
        f"- Testcode: {'enthalten' if tests else 'ausgelassen (`--tests` nimmt ihn auf)'}",
        f"- Erzeugt mit `tools/extract/code_context.py`, {len(crates)} Crates\n",
        "| Crate | Pfad | Dateien |",
        "|---|---|---:|",
    ]
    out += [f"| `{c.name}` | `{c.path.as_posix()}` | {len(c.files)} |" for c in crates]
    return "\n".join(out) + "\n"


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument("--ebene", choices=LEVELS, default="signaturen")
    ap.add_argument("-c", "--crate", action="append", default=[],
                    help="nur dieses Crate (mehrfach möglich, `store` = `contextra-store`)")
    ap.add_argument("--tests", action="store_true", help="Testcode mit aufnehmen")
    ap.add_argument("--ohne-doku", action="store_true", help="Doku-Kommentare weglassen")
    ap.add_argument("--aufteilen", action="store_true", help="eine Datei je Crate plus Index")
    ap.add_argument("--stdout", action="store_true", help="auf die Standardausgabe schreiben")
    ap.add_argument("--liste", action="store_true", help="Crates auflisten und beenden")
    ap.add_argument("-o", "--out", type=Path, help=f"Zielverzeichnis oder Zieldatei *.md (Standard: {DEFAULT_OUT})")
    ap.add_argument("--root", type=Path, default=ROOT, help=argparse.SUPPRESS)
    args = ap.parse_args(argv)

    root = args.root.resolve()
    crates = select(discover(root, args.tests), args.crate)
    if args.liste:
        for c in crates:
            print(f"{c.name:28} {len(c.files):4} Dateien  {c.path.as_posix()}")
        return 0
    if not crates:
        print("Keine Crates gefunden.", file=sys.stderr)
        return 1

    head = header(root, crates, args.ebene, args.tests)
    parts = {c.name: render_crate(root, c, args.ebene, args.tests, not args.ohne_doku)
             for c in crates}
    if args.stdout:
        sys.stdout.write("\n".join([head, *parts.values()]))
        return 0

    out = args.out or root / DEFAULT_OUT
    datei = out.suffix == ".md" and not args.aufteilen
    (out.parent if datei else out).mkdir(parents=True, exist_ok=True)
    if args.aufteilen:
        target = out / args.ebene
        target.mkdir(exist_ok=True)
        for name, text in parts.items():
            (target / f"{name}.md").write_text(text, encoding="utf-8")
        (target / "INDEX.md").write_text(head, encoding="utf-8")
        size = sum(len(t.encode()) for t in parts.values())
    else:
        scope = "-".join(c.name for c in crates) if args.crate else "gesamt"
        target = out if datei else out / f"{scope}.{args.ebene}.md"
        text = "\n".join([head, *parts.values()])
        target.write_text(text, encoding="utf-8")
        size = len(text.encode())
    print(f"{len(crates)} Crates, {size / 1e6:.1f} MB (~{size // 4000}k Tokens) → {target}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except BrokenPipeError:  # z. B. `... --stdout | head`
        os.dup2(os.open(os.devnull, os.O_WRONLY), sys.stdout.fileno())
        sys.exit(0)
