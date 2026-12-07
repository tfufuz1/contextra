"""F4-06: [profile.bench] darf nicht von [profile.release] abweichen (Benchmarks messen das Release-Verhalten)."""

import re
import unittest
from pathlib import Path

_CARGO = Path(__file__).resolve().parents[2] / "Cargo.toml"


def _profile_body(text: str, name: str) -> str:
    m = re.search(rf"^\[profile\.{re.escape(name)}\]\n(.*?)(?=^\[|\Z)", text, re.S | re.M)
    return m.group(1) if m else ""


class BenchProfileTest(unittest.TestCase):
    def test_bench_profile_does_not_override_overflow_checks(self):
        text = _CARGO.read_text(encoding="utf-8")
        bench = _profile_body(text, "bench")
        self.assertIn('inherits = "release"', bench)
        self.assertNotRegex(bench, r"(?m)^\s*overflow-checks\s*=")

    def test_bench_profile_is_release_equivalent_for_overflow(self):
        text = _CARGO.read_text(encoding="utf-8")
        release = _profile_body(text, "release")
        bench = _profile_body(text, "bench")
        self.assertRegex(release, r"(?m)^overflow-checks\s*=\s*true")
        self.assertNotRegex(bench, r"(?m)^overflow-checks\s*=\s*false")


if __name__ == "__main__":
    unittest.main()
