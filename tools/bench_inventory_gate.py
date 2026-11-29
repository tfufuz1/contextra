#!/usr/bin/env python3
"""Fail when a Criterion bench is missing Cargo's custom harness configuration."""

from __future__ import annotations

import argparse
import re
import sys
import tempfile
from pathlib import Path


def bench_entries(manifest: str) -> dict[str, str]:
    entries = {}
    for match in re.finditer(r"^\[\[bench\]\]\s*\n(.*?)(?=^\[|\Z)", manifest, re.M | re.S):
        name = re.search(r'^\s*name\s*=\s*"([^"]+)"', match.group(1), re.M)
        if name:
            entries[name.group(1)] = match.group(1)
    return entries


def check_crate(crate: Path) -> list[str]:
    manifest_path = crate / "Cargo.toml"
    if not manifest_path.is_file():
        return [f"{manifest_path}: Cargo.toml fehlt"]

    entries = bench_entries(manifest_path.read_text(encoding="utf-8"))
    failures = []
    for source in sorted((crate / "benches").glob("*.rs")):
        contents = source.read_text(encoding="utf-8")
        if "criterion_main!" not in contents and "criterion_group!" not in contents:
            continue
        entry = entries.get(source.stem)
        if entry is None:
            failures.append(f"{source}: Criterion-Bench fehlt als [[bench]]-Target")
        elif re.search(r"^\s*harness\s*=\s*false\b", entry, re.M) is None:
            failures.append(f"{source}: [[bench]] braucht `harness = false`")
    return failures


def self_test() -> None:
    with tempfile.TemporaryDirectory() as tmp:
        crate = Path(tmp)
        (crate / "benches").mkdir()
        source = crate / "benches" / "criterion_case.rs"
        source.write_text("criterion_main!(benches);", encoding="utf-8")
        assert check_crate(crate)
        (crate / "Cargo.toml").write_text(
            '[[bench]]\nname = "criterion_case"\nharness = false\n',
            encoding="utf-8",
        )
        assert not check_crate(crate)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        self_test()

    failures = []
    for crate in sorted((args.root / "crates").glob("*/Cargo.toml")):
        failures.extend(check_crate(crate.parent))
    for crate in sorted((args.root / "benchmarks").glob("*/Cargo.toml")):
        failures.extend(check_crate(crate.parent))

    print("\n".join(failures) if failures else "ok")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
