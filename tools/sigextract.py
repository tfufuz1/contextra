#!/usr/bin/env python3
"""Signatur-Extraktor für Rust (ohne Compiler): maskiert Kommentare/Strings,
findet struct/enum/union/trait/type/fn/impl-Deklarationen, überspringt
#[cfg(test)]- und #[test]-Bereiche. Ausgabe: JSON-Lines je Item."""
import json, os, re, sys

REPO, OUT = sys.argv[1], sys.argv[2]
SCAN = ["crates", "benchmarks/contextra-bench/src", "tests/arch/src",
        "tests/e2e/src", "tools/storebench/src", "tools/local-llm/contextra-dev/src"]
SKIP_DIRS = {"tests", "benches", "examples", "fuzz", "target", ".git"}
CHAR = re.compile(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F]{1,6}\}|.)|[^\\'\n])'")
RAW = re.compile(r'r(#*)"')
DECL = re.compile(
    r'^[ \t]*((?:pub(?:[ \t]*\([^)]*\))?[ \t]+)?)'
    r'((?:default[ \t]+)?(?:const[ \t]+)?(?:async[ \t]+)?(?:unsafe[ \t]+)?'
    r'(?:extern(?:[ \t]*\S*)?[ \t]+)?)'
    r'(struct|enum|union|trait|type|fn|impl)\b[ \t]*', re.M)
TESTATTR = re.compile(r'#\[\s*(?:cfg\(\s*test\s*\)|test)\s*\]')


def mask(src, strings):
    """Kommentare (und bei strings=False auch Literal-Inhalte) durch Leerzeichen ersetzen."""
    out = list(src); n = len(src)

    def blank(a, b):
        for k in range(a, b):
            if out[k] != "\n":
                out[k] = " "
    i = 0
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i); j = n if j < 0 else j
            blank(i, j); i = j; continue
        if src.startswith("/*", i):
            d, j = 1, i + 2
            while j < n and d:
                if src.startswith("/*", j): d += 1; j += 2
                elif src.startswith("*/", j): d -= 1; j += 2
                else: j += 1
            blank(i, j); i = j; continue
        pre = 0
        if c == "b" and i + 1 < n and src[i + 1] in 'r"\'':
            pre = 1
        start = i + pre
        prev = src[i - 1] if i > 0 else " "
        if start < n and src[start] == "r" and not (prev.isalnum() or prev == "_"):
            m = RAW.match(src, start)
            if m:
                end = '"' + m.group(1)
                j = src.find(end, m.end())
                j = n if j < 0 else j
                if not strings: blank(m.end(), j)
                i = min(n, j + len(end)); continue
        if start < n and src[start] == '"' and not (pre == 0 and prev.isalnum()):
            j = start + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            if not strings: blank(start + 1, j)
            i = j + 1; continue
        if c == "'":
            m = CHAR.match(src, i)
            if m:
                if not strings: blank(m.start() + 1, m.end() - 1)
                i = m.end(); continue
        i += 1
    return "".join(out)


def match_brace(code, pos):
    """pos zeigt auf '{'; liefert Index hinter dem passenden '}'."""
    d = 0
    for j in range(pos, len(code)):
        if code[j] == "{": d += 1
        elif code[j] == "}":
            d -= 1
            if d == 0: return j + 1
    return len(code)


def header_end(code, pos):
    """Erstes '{' oder ';' auf Klammertiefe 0 ab pos."""
    p = 0
    for j in range(pos, len(code)):
        ch = code[j]
        if ch in "([": p += 1
        elif ch in ")]": p -= 1
        elif p <= 0 and ch in "{;": return j, ch
    return len(code), ""


def crate_name(path):
    d = os.path.dirname(path)
    while True:
        cm = os.path.join(d, "Cargo.toml")
        if os.path.exists(cm):
            txt = open(cm, encoding="utf-8").read()
            if "[package]" in txt:
                m = re.search(r'^name\s*=\s*"([^"]+)"', txt, re.M)
                return m.group(1)
        if os.path.abspath(d) == os.path.abspath(REPO): return "?"
        d = os.path.dirname(d)


def dedent_clean(s):
    lines = [l.rstrip() for l in s.splitlines()]
    lines = [l for l in lines if l.strip()]
    if not lines: return ""
    ind = min(len(l) - len(l.lstrip()) for l in lines)
    return "\n".join(l[ind:] for l in lines)


def one_line(s):
    return re.sub(r"\s+", " ", s).strip()


def extract_file(path):
    src = open(path, encoding="utf-8").read()
    code = mask(src, strings=False)      # Code ohne Kommentare/Literal-Inhalte
    disp = mask(src, strings=True)       # nur Kommentare entfernt (für Anzeige)
    # Testbereiche ausschließen
    excl = []
    for m in TESTATTR.finditer(code):
        h, _ = header_end(code, m.end())
        end = match_brace(code, h) if _ == "{" else h + 1
        excl.append((m.start(), end))
    def in_excl(p): return any(a <= p < b for a, b in excl)

    macros = []
    for m in re.finditer(r"macro_rules!\s*\w+\s*\{", code):
        macros.append((m.start(), match_brace(code, m.end() - 1)))
    def in_macro(p): return any(a <= p < b for a, b in macros)

    items = []
    for m in DECL.finditer(code):
        if in_excl(m.start()): continue
        kw = m.group(3); kwpos = m.start(3)
        vis = m.group(1).strip() or "privat"
        qual = m.group(2).strip()
        h, term = header_end(code, m.end())
        if kw in ("struct", "enum", "union"):
            end = match_brace(code, h) if term == "{" else h + 1
        elif kw == "impl" or kw == "trait":
            end = match_brace(code, h) if term == "{" else h + 1
        else:
            end = h + 1
        body_start = kwpos
        if kw in ("struct", "enum", "union", "type"):
            sig_raw = disp[m.start():end]
            sig = dedent_clean(sig_raw)
            hdr = one_line(disp[m.start():h])
        else:
            hdr = one_line(disp[m.start():h])
            sig = hdr + ";" if term == ";" else hdr
        # Name
        rest = code[m.end(3):h]
        if kw == "impl":
            name = one_line(disp[kwpos:h]).replace("impl", "", 1).strip()
        else:
            nm = re.match(r"\s*([A-Za-z_]\w*|\$\w+)", code[m.end(3):m.end(3) + 200])
            name = nm.group(1) if nm else "?"
        items.append(dict(kind=kw, name=name, vis=vis, qual=qual,
                          start=kwpos, body_end=end, sig=sig, hdr=hdr,
                          line=src.count("\n", 0, m.start()) + 1,
                          container=kw in ("impl", "trait"),
                          makro=in_macro(m.start())))
    # Elternteil: innerster impl/trait-Block
    blocks = [it for it in items if it["container"]]
    for it in items:
        parent = ""
        best = None
        for b in blocks:
            if b is it: continue
            if b["start"] < it["start"] < b["body_end"]:
                if best is None or b["start"] > best["start"]:
                    best = b
        if best is not None:
            parent = best["hdr"]
        it["parent"] = parent
    return items


def main():
    rows = []
    stats = {}
    for d in SCAN:
        base = os.path.join(REPO, d)
        for root, dirs, files in os.walk(base):
            dirs[:] = [x for x in dirs if x not in SKIP_DIRS]
            for f in files:
                if not f.endswith(".rs"): continue
                p = os.path.join(root, f)
                rel = os.path.relpath(p, REPO)
                if any(part in SKIP_DIRS for part in os.path.relpath(p, base).split(os.sep)): continue
                kr = crate_name(p)
                for it in extract_file(p):
                    if it["kind"] == "impl" or it["kind"] == "trait":
                        pass
                    rows.append(dict(krate=kr, file=rel, line=it["line"],
                                     kind=it["kind"], name=it["name"], vis=it["vis"],
                                     parent=it["parent"], sig=it["sig"],
                                     makro=it["makro"]))
    os.makedirs(OUT, exist_ok=True)
    byk = {}
    for r in rows:
        byk.setdefault(r["krate"], []).append(r)
    for k, rs in byk.items():
        with open(os.path.join(OUT, k + ".jsonl"), "w", encoding="utf-8") as fh:
            for r in rs: fh.write(json.dumps(r, ensure_ascii=False) + "\n")
    json.dump(sorted(byk.keys()), open(os.path.join(OUT, "_crates.json"), "w"))
    print("items:", len(rows), "crates:", len(byk))

main()
