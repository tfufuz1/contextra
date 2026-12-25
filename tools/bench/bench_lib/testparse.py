"""Gemeinsame Auswertung fuer bench_all.py (nur Standardbibliothek).

Enthaelt: nextest-/libtest-Parser, Test-Feature-Auswahl, Loom-cfg-Wahl, Produktionscode-Filter,
Recall-Zeilen aus Bench-Ausgaben.
"""
from __future__ import annotations

import re
from pathlib import Path

# Features, ohne die Teile der Testsuite still nicht kompiliert werden (nur falls im Crate definiert).
TEST_FEATURES = ("fault-injection", "test-hooks", "inspect", "legacy-wal-key")

_ANSI = re.compile(r"\x1b\[[0-9;]*m")
_NX_LINE = re.compile(
    r"^\s*(?:TRY \d+ )?(PASS|FAIL|LEAK-FAIL|LEAK|TIMEOUT|ABORT|XFAIL|SIG[A-Z0-9]+|FLAKY \d+/\d+)"
    r"\s+\[\s*>?\s*([\d.]+)s\]\s+(?:\(\s*[\d─]+/\s*\d+\)\s+)?(\S+)\s+(\S+)\s*$"
)
_NX_START = re.compile(r"^\s*Starting (\d+) tests? across (\d+) binar", re.M)
_NX_SUMMARY = re.compile(r"^\s*Summary \[[^\]]*\]\s+(\d+)(?:/(\d+))? tests? run:(.*)$", re.M)
_PANIC = re.compile(r"^\s*thread '.*' (?:\(\d+\) )?panicked at (.+?):?\s*$")


def is_nextest(text: str) -> bool:
    return bool(_NX_START.search(_ANSI.sub("", text)))


def parse_nextest(text: str) -> dict:
    """-> {tests: [(binary, test, ok|FAILED)], seconds: {(b,t): s}, messages: {test: msg},
          planned: int|None, summary: str, binaries: [(binary, ok, rot, ignored, sek)]}"""
    results: dict = {}
    seconds: dict = {}
    messages: dict = {}
    timeouts: list[tuple[str, str]] = []
    aborts: list[tuple[str, str, str]] = []
    current = None
    lines = _ANSI.sub("", text).splitlines()
    for i, line in enumerate(lines):
        m = _NX_LINE.match(line)
        if m:
            status, secs, binary, test = m.groups()
            ok = status.startswith(("PASS", "FLAKY", "XFAIL")) or status == "LEAK"
            key = (binary, test)
            results[key] = "ok" if ok else "FAILED"
            seconds[key] = float(secs)
            current = None if ok else key
            if not ok and status != "FAIL":
                messages.setdefault(test, status)
            if status == "TIMEOUT":
                timeouts.append((binary, test))
            elif status == "ABORT" or status.startswith("SIG"):
                aborts.append((binary, test, status))
            continue
        if current:
            p = _PANIC.match(line)
            err = line.strip().startswith("Error:") or "did not panic as expected" in line
            if p or err:
                tail = " | ".join(x.strip() for x in lines[i + 1:i + 3] if x.strip()) if p else ""
                msg = f"{p.group(1)}: {tail}" if p else line.strip()
                if messages.get(current[1], "FAIL") in ("FAIL",) or current[1] not in messages:
                    messages[current[1]] = msg[:300]
                current = None
    clean = "\n".join(lines)
    planned = sum(int(m.group(1)) for m in _NX_START.finditer(clean)) or None
    summaries = [m.group(0).strip() for m in _NX_SUMMARY.finditer(clean)]
    per_bin: dict = {}
    for (binary, test), st in results.items():
        b = per_bin.setdefault(binary, [0, 0, 0.0])
        b[0 if st == "ok" else 1] += 1
        b[2] += seconds[(binary, test)]
    return dict(tests=[(b, t, s) for (b, t), s in results.items()], seconds=seconds, messages=messages,
                timeouts=timeouts, aborts=aborts,
                planned=planned, summary=summaries[-1] if summaries else "",
                binaries=[(b, v[0], v[1], 0, round(v[2], 3)) for b, v in per_bin.items()])


_IGNORE_FN = re.compile(r'#\[ignore\s*=\s*"((?:\\.|[^"\\])*)"\s*\]\s*(?:#\[[^\n]*\]\s*)*(?:pub(?:\([a-z]+\))?\s+)?(?:async\s+)?fn\s+(\w+)')


def known_red_tests(crate_dir: Path) -> set:
    """Absichtlich rote Tests: `#[ignore = "…"]` mit Namen `v0_red_…` oder Begruendung „… offen …“."""
    out: set = set()
    for sub in ("src", "tests"):
        for f in (crate_dir / sub).rglob("*.rs"):
            for reason, name in _IGNORE_FN.findall(f.read_text(errors="replace")):
                if name.startswith("v0_red_") or re.search(r"\boffen\b", reason):
                    out.add(name)
    return out


def classify_runs(results: list, labels_main: list, known_red: bool = False) -> str:
    """[(Lauf, ok|FAILED|ignored|MISSING)] eines Tests -> "flaky", "rot", "absicht-rot" oder "".

    Laeufe ausserhalb von `labels_main` (`ign`) zaehlen mit: ein nur dort gescheiterter Test ist rot."""
    main = [s for l, s in results if l in labels_main and s != "ignored"]
    other = [s for l, s in results if l not in labels_main and s != "ignored"]
    if len(set(main)) > 1 or (main and len(main) < len(labels_main)):
        return "flaky"
    states = set(main or other)
    if states == {"FAILED"}:
        return "absicht-rot" if known_red else "rot"
    if "FAILED" in other:
        return "flaky" if main else "rot"
    return ""


def features_for(manifest: dict, defined=None, required=()) -> list:
    """Test-Features eines Crates: definierte TEST_FEATURES plus required-features aller Test-Ziele."""
    defined = set(defined if defined is not None else (manifest.get("features") or {}))
    req = set(required)
    for t in manifest.get("test") or []:
        req.update(t.get("required-features") or [])
    return sorted({f for f in TEST_FEATURES if f in defined} | req)


def loom_cfg(crate_dir: Path) -> str:
    """Eigener cfg-Name des Crates (`contextra_loom`, `contextra_engine_loom`; E-44), sonst `loom`."""
    for sub in ("src", "tests"):
        for f in (crate_dir / sub).rglob("*.rs"):
            m = re.search(r"cfg[^\n]*\b(contextra(?:_[a-z]+)?_loom)\b", f.read_text(errors="replace"))
            if m:
                return m.group(1)
    return "loom"


def loom_models(files: dict) -> tuple:
    """Aus {Name: Quelltext}: (Dateien mit `loom::model`, davon mit nachgebauten Typen).

    Kommentare zaehlen nicht; ein Dateiname oder das Wort `loom` allein ist kein Modell."""
    models, copies = [], []
    for name, text in files.items():
        code = re.sub(r"//.*$", "", text, flags=re.M)
        if not re.search(r"\bloom::model\b", code):
            continue
        models.append(name)
        if re.search(r"\bstruct\s+(Mock\w+|Loom\w+|\w*Model\w*)", code):
            copies.append(name)
    return models, copies


def _strip_cfg_test_blocks(text: str) -> str:
    """Entfernt Kommentarzeilen und jedes `#[cfg(test)]`-Item (Klammerzaehlung mit String-/Kommentar-Erkennung)."""
    text = re.sub(r"^\s*//.*$", "", text, flags=re.M)
    n = len(text)
    out, pos = [], 0
    for m in re.finditer(r"#\[cfg\((?:all\()?\s*test\b[^\]]*\]", text):
        if m.start() < pos:
            continue
        out.append(text[pos:m.start()])
        i, depth = m.end(), 0
        while i < n:
            c = text[i]
            # Zeilenkommentar
            if c == "/" and i + 1 < n and text[i + 1] == "/":
                j = text.find("\n", i + 2)
                i = n if j < 0 else j + 1
                continue
            # Blockkommentar (geschachtelt)
            if c == "/" and i + 1 < n and text[i + 1] == "*":
                i += 2
                bc = 1
                while i < n and bc > 0:
                    if text[i] == "/" and i + 1 < n and text[i + 1] == "*":
                        bc += 1
                        i += 2
                    elif text[i] == "*" and i + 1 < n and text[i + 1] == "/":
                        bc -= 1
                        i += 2
                    else:
                        i += 1
                continue
            # Raw-String r#"..."#
            if c == "r" and i + 1 < n and (text[i + 1] == '"' or text[i + 1] == "#"):
                j = i + 1
                hashes = 0
                while j < n and text[j] == "#":
                    hashes += 1
                    j += 1
                if j < n and text[j] == '"':
                    end_pat = '"' + ("#" * hashes)
                    k = text.find(end_pat, j + 1)
                    i = n if k < 0 else k + len(end_pat)
                    continue
            # Normales String-Literal "..."
            if c == '"':
                i += 1
                while i < n:
                    if text[i] == "\\":
                        i += 2
                    elif text[i] == '"':
                        i += 1
                        break
                    else:
                        i += 1
                continue
            # Char-Literal '{', '}', '\n' (nicht mit Lifetime 'a verwechseln)
            if c == "'":
                if i + 2 < n and text[i + 1] == "\\" and text[i + 2] != "'":
                    k = text.find("'", i + 3)
                    if k != -1 and k - i <= 10:
                        i = k + 1
                        continue
                elif i + 2 < n and text[i + 2] == "'":
                    i += 3
                    continue
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth <= 0:
                    i += 1
                    break
            elif c == ";" and depth == 0:
                i += 1
                break
            i += 1
        pos = i
    out.append(text[pos:])
    return "".join(out)


def production_sources(crate_dir: Path) -> list:
    """[(Pfad, Quelltext ohne Testanteile)] fuer src/, ohne Testmodule in eigenen Dateien."""
    src = crate_dir / "src"
    if not src.is_dir():
        return []
    files = sorted(src.rglob("*.rs"))
    test_only: set = set()
    for f in files:
        txt = f.read_text(errors="replace")
        base = f.parent if f.name in ("lib.rs", "mod.rs", "main.rs") else f.parent / f.stem
        for name in re.findall(r"#\[cfg\((?:all\()?\s*test\b[^\]]*\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;", txt):
            test_only.update({base / f"{name}.rs", base / name})
    out = []
    for f in files:
        rel = f.relative_to(src)
        if "tests" in rel.parts[:-1] or f.name == "tests.rs" or f.stem.endswith("_tests"):
            continue
        if f in test_only or any(p in test_only for p in f.parents):
            continue
        out.append((f, _strip_cfg_test_blocks(f.read_text(errors="replace"))))
    return out


def parse_recall_lines(text: str) -> list:
    """Zeilen wie '[label] Recall@10: 0.32 ...' oder 'recall@10 = 0.9' -> [{label, k, recall}]."""
    rows = []
    column = None  # (k, Spaltenindex, Name der ersten Spalte) einer Tabelle mit Kopfspalte "Recall@k"
    for line in _ANSI.sub("", text).splitlines():
        cells = line.split()
        header = [i for i, c in enumerate(re.split(r"\t+", line.strip())) if re.fullmatch(r"Recall@\d+", c.strip())]
        if header:
            names = re.split(r"\t+", line.strip())
            column = (int(names[header[0]].split("@")[1]), header[0], names[0].strip())
            continue
        if column:
            fields = re.split(r"\t+", line.strip())
            k, idx, key = column
            if len(fields) > idx and re.fullmatch(r"[01]\.\d+", fields[idx].strip()) and cells[0].isdigit():
                rows.append(dict(label=f"{key}={fields[0].strip()}", k=k, recall=float(fields[idx])))
                continue
            column = None
        m = re.search(r"recall@(\d+)(?!\s*loss)\s*[:=]\s*([01](?:\.\d+)?)\b", line, re.I)
        if m:
            label = re.match(r"\s*\[([^\]]+)\]", line)
            rows.append(dict(label=label.group(1) if label else line.strip()[:80],
                             k=int(m.group(1)), recall=float(m.group(2))))
    return rows
