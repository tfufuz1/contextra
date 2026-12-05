"""F4-04: clippy und test laufen auf allen Tier-1-Plattformen (SPEC §10.1, D-57)."""

import re
import unittest
from pathlib import Path

_REPO = Path(__file__).resolve().parents[2]
_CI = _REPO / ".github" / "workflows" / "ci.yml"


def _job_block(text: str, job: str) -> str:
    m = re.search(rf"^  {re.escape(job)}:\n(.*?)(?=^  \S|\Z)", text, re.S | re.M)
    return m.group(1) if m else ""


class CiMatrixTest(unittest.TestCase):
    def _text(self) -> str:
        return _CI.read_text(encoding="utf-8")

    def test_clippy_and_test_cover_all_tier1_platforms(self):
        text = self._text()
        for job in ("clippy", "test"):
            block = _job_block(text, job)
            self.assertIn("matrix:", block, f"{job}: keine Matrix")
            for os_name in ("ubuntu-latest", "macos-latest", "windows-latest"):
                self.assertIn(os_name, block, f"{job}: {os_name} fehlt")

    def test_non_linux_is_non_blocking_until_owner_decides(self):
        block = _job_block(self._text(), "test")
        self.assertIn("continue-on-error: ${{ matrix.os != 'ubuntu-latest' }}", block)


if __name__ == "__main__":
    unittest.main()
