#!/usr/bin/env python3
"""Generiert `docs/WORKSPACE_MAP.md` direkt aus `cargo metadata` und `capabilities.toml`.

Aufruf:
    python3 tools/generate_workspace_map.py [--check]

Mit `--check` wird geprüft, ob `docs/WORKSPACE_MAP.md` exakt dem aktuellen
Workspace-Zustand entspricht (Exit 0 = synchron, Exit 1 = Drift).
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def load_metadata(root: Path) -> dict:
    proc = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1"],
        cwd=root,
        capture_output=True,
        text=True,
        check=True,
    )
    return json.loads(proc.stdout)


def uncompiled_top_level_tests(manifest_path: Path, declared_test_paths: set[Path]) -> list[str]:
    manifest_text = manifest_path.read_text(encoding="utf-8")
    if "autotests = false" not in manifest_text and "autotests=false" not in manifest_text:
        return []
    tdir = manifest_path.parent / "tests"
    if not tdir.is_dir():
        return []
    referenced = set(declared_test_paths)
    for d in declared_test_paths:
        if not d.exists():
            continue
        txt = d.read_text(encoding="utf-8", errors="ignore")
        for mod_name in re.findall(r"^\s*(?:pub\s+)?mod\s+([a-zA-Z0-9_]+)\s*;", txt, re.M):
            c1 = d.parent / f"{mod_name}.rs"
            c2 = d.parent / mod_name / "mod.rs"
            if c1.exists():
                referenced.add(c1.resolve())
            if c2.exists():
                referenced.add(c2.resolve())
        for path_attr in re.findall(r'#\[path\s*=\s*"([^"]+)"\]', txt):
            c = (d.parent / path_attr).resolve()
            if c.exists():
                referenced.add(c)
    return sorted(p.name for p in tdir.glob("*.rs") if p.resolve() not in referenced)


def render(root: Path) -> str:
    meta = load_metadata(root)
    with (root / "capabilities.toml").open("rb") as f:
        cap = tomllib.load(f)
    cap_crates = cap.get("crates", {})

    ws_ids = set(meta["workspace_members"])
    default_ids = set(meta.get("workspace_default_members", []))
    pkgs = {p["id"]: p for p in meta["packages"] if p["id"] in ws_ids}
    ws_names = {p["name"] for p in pkgs.values()}

    toolchain = (root / "rust-toolchain.toml").read_text(encoding="utf-8")
    tc_match = re.search(r'channel\s*=\s*"([^"]+)"', toolchain)
    tc_channel = tc_match.group(1) if tc_match else "unbekannt"

    ring_order = {"Ring 0": 0, "Ring 1": 1, "Ring 2": 2, "Ring 3": 3, "Ring 4": 4, "Tooling": 99}

    rows = []
    autotest_rows = []
    for pid, p in pkgs.items():
        name = p["name"]
        cmeta = cap_crates.get(name, {})
        ring = cmeta.get("ring", "Tooling")
        maturity = cmeta.get("maturity", "–")
        in_default = "ja" if pid in default_ids else "nein"
        rel_dir = str(Path(p["manifest_path"]).parent.relative_to(root))

        norm_deps = sorted(
            f"`{d['name']}`" + (" (opt)" if d.get("optional") else "")
            for d in p["dependencies"]
            if d["kind"] is None and d["name"] in ws_names
        )
        feats = sorted(k for k in p["features"].keys() if k != "default")
        def_feats = p["features"].get("default", [])
        feat_str = ", ".join(f"`{k}`" for k in feats) if feats else "–"
        if def_feats:
            feat_str += f" (Default: {', '.join(f'`{x}`' for x in def_feats)})"

        declared_tests = {
            Path(t["src_path"]).resolve() for t in p["targets"] if "test" in t["kind"]
        }
        uncompiled = uncompiled_top_level_tests(Path(p["manifest_path"]), declared_tests)
        if uncompiled:
            autotest_rows.append((name, len(declared_tests), len(uncompiled), uncompiled))

        rows.append((
            ring_order.get(ring, 50),
            name,
            ring,
            maturity,
            in_default,
            rel_dir,
            ", ".join(norm_deps) if norm_deps else "–",
            feat_str,
        ))

    rows.sort(key=lambda r: (r[0], r[1]))

    out = [
        "# Workspace-Karte (`docs/WORKSPACE_MAP.md`)",
        "",
        "> **Automatisch generiert** durch `python3 tools/generate_workspace_map.py` aus `cargo metadata --no-deps` und `capabilities.toml`. Nicht manuell bearbeiten.",
        "",
        "## Übersicht (Verifiziert)",
        "",
        f"- **Toolchain (`rust-toolchain.toml`):** Rust `{tc_channel}`",
        f"- **Workspace-Mitglieder:** {len(ws_ids)} Crates ({len(default_ids)} `default-members`, {len(ws_ids) - len(default_ids)} nur mit `--workspace` oder `-p`)",
        "",
        "## Crates, Ringe, Abhängigkeiten und Features",
        "",
        "| Crate | Ring | Reife | Default-Member | Pfad | Interne `[dependencies]` | Cargo-Features |",
        "| --- | --- | --- | --- | --- | --- | --- |",
    ]
    for _, name, ring, mat, in_def, rel_dir, deps_s, feat_s in rows:
        out.append(f"| `{name}` | {ring} | {mat} | {in_def} | `{rel_dir}` | {deps_s} | {feat_s} |")

    out.append("")
    out.append("## Test-Erreichbarkeit (`autotests = false`)")
    out.append("")
    if autotest_rows:
        out.append("Folgende Crates setzen `autotests = false` und enthalten Top-Level-Dateien unter `tests/*.rs`, die über kein deklariertes `[[test]]`-Ziel eingebunden werden:")
        out.append("")
        out.append("| Crate | Deklarierte `[[test]]`-Ziele | Unkompilierte `tests/*.rs` | Dateien (Auszug) |")
        out.append("| --- | --- | --- | --- |")
        for name, dec_n, unc_n, files in autotest_rows:
            preview = ", ".join(f"`{x}`" for x in files[:6])
            if len(files) > 6:
                preview += f" (+{len(files) - 6} weitere)"
            out.append(f"| `{name}` | {dec_n} | {unc_n} | {preview} |")
    else:
        out.append("Alle Top-Level-Testdateien unter `tests/*.rs` sind über `[[test]]`-Ziele erreichbar.")
    out.append("")
    return "\n".join(out)


def main() -> int:
    parser = argparse.ArgumentParser(description="Generiert docs/WORKSPACE_MAP.md aus cargo metadata.")
    parser.add_argument("--check", action="store_true", help="Prüft Aktualität ohne zu schreiben.")
    args = parser.parse_args()

    target = ROOT / "docs/WORKSPACE_MAP.md"
    expected = render(ROOT)
    if args.check:
        if not target.exists():
            print("FEHLER: docs/WORKSPACE_MAP.md fehlt. Erzeugen mit: python3 tools/generate_workspace_map.py", file=sys.stderr)
            return 1
        actual = target.read_text(encoding="utf-8")
        if actual != expected:
            print("FEHLER: docs/WORKSPACE_MAP.md ist veraltet. Aktualisieren mit: python3 tools/generate_workspace_map.py", file=sys.stderr)
            return 1
        print("OK: docs/WORKSPACE_MAP.md ist synchron mit cargo metadata und capabilities.toml.")
        return 0

    target.write_text(expected, encoding="utf-8")
    print(f"Geschrieben: {target.relative_to(ROOT)} ({len(expected.splitlines())} Zeilen)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
