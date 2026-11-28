#!/usr/bin/env python3
"""Loom-Gate fuer contextra-store (WP-S14, INV-V1).

Prueft statisch, dass Loom-Modelle echten Produktionscode treiben:
  1. Jede crates/contextra-store/tests/loom_*.rs importiert `contextra_store::`.
  2. Keine `struct Mock*`-Attrappen in Loom-Tests oder loom-Modulen des Stores.
  3. `loom` ist nur als `cfg(loom)`-Abhaengigkeit deklariert (nicht in dev-dependencies).
  4. `#![forbid(unsafe_code)]` bleibt in lib.rs (ersetzt Miri-Scope, K4).

Exit 0 = gruen, 1 = Verletzung. Aufruf: python3 tools/store_loom_gate.py
"""
from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
CRATE = ROOT / "crates" / "contextra-store"


def main() -> int:
    errors: list[str] = []

    loom_tests = sorted((CRATE / "tests").glob("loom_*.rs"))
    if not loom_tests:
        errors.append("keine tests/loom_*.rs gefunden (Gate ohne Modelle ist leer)")

    for path in loom_tests:
        text = path.read_text(encoding="utf-8")
        rel = path.relative_to(ROOT)
        if "contextra_store::" not in text:
            errors.append(f"{rel}: importiert kein contextra_store:: (Attrappe?)")
        if re.search(r"\bstruct\s+Mock", text):
            errors.append(f"{rel}: enthaelt struct Mock* (Attrappe)")

    for path in (CRATE / "src").rglob("*.rs"):
        if re.search(r"\bstruct\s+Mock", path.read_text(encoding="utf-8")):
            errors.append(f"{path.relative_to(ROOT)}: struct Mock* im Produktionscode")

    manifest = (CRATE / "Cargo.toml").read_text(encoding="utf-8")
    dev_section = re.search(r"\[dev-dependencies\](.*?)(?=\n\[|\Z)", manifest, re.S)
    if dev_section and re.search(r"^loom\s*=", dev_section.group(1), re.M):
        errors.append("Cargo.toml: loom in [dev-dependencies]; erwartet [target.'cfg(loom)'.dependencies]")
    if not re.search(r"\[target\.'cfg\(loom\)'\.dependencies\][^\[]*loom\s*=", manifest, re.S):
        errors.append("Cargo.toml: keine [target.'cfg(loom)'.dependencies] mit loom")

    lib = (CRATE / "src" / "lib.rs").read_text(encoding="utf-8")
    if "#![forbid(unsafe_code)]" not in lib:
        errors.append("lib.rs: #![forbid(unsafe_code)] fehlt")

    if errors:
        print("store_loom_gate: ROT")
        for e in errors:
            print(f"  - {e}")
        return 1
    print(f"store_loom_gate: GRUEN ({len(loom_tests)} Loom-Testdateien)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
