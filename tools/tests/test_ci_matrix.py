"""F4-04, B-33: clippy, test und das Löschgate laufen auf Linux, macOS und Windows (D-195)."""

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

    def test_all_platforms_run_on_every_event(self):
        text = self._text()
        for job in ("clippy", "test", "erase-cross-platform"):
            block = _job_block(text, job)
            # Fest statt nach Ereignis: sonst liefen macOS und Windows bei Push und PR nicht mit.
            self.assertIn(
                "os: [ubuntu-latest, macos-latest, windows-latest]", block, f"{job}: Matrix"
            )

    def test_steps_use_bash_on_every_platform(self):
        # PowerShell meldet bei mehreren Kommandos nur den Rückgabewert des letzten.
        self.assertRegex(self._text(), r"(?m)^defaults:\n  run:\n    shell: bash$")

    def test_non_linux_is_non_blocking_until_owner_decides(self):
        block = _job_block(self._text(), "test")
        self.assertIn("continue-on-error: ${{ matrix.os != 'ubuntu-latest' }}", block)


if __name__ == "__main__":
    unittest.main()
