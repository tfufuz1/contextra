"""F4-05: verify.sh darf bei Durability-Pfaden ohne --fault nicht COMPLETE liefern (AGENTS.md Regel 4)."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

_REPO = Path(__file__).resolve().parents[2]
_VERIFY = _REPO / "scripts" / "verify.sh"


def _git(cwd: Path, *args: str) -> None:
    subprocess.run(
        ["git", *args],
        cwd=cwd,
        check=True,
        capture_output=True,
        env={**os.environ, "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@t",
             "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@t"},
    )


class VerifyDurabilityScopeTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.repo = Path(self._tmp.name) / "repo"
        (self.repo / "scripts").mkdir(parents=True)
        shutil.copy(_VERIFY, self.repo / "scripts" / "verify.sh")
        _git(self.repo, "init", "-q", "-b", "main")
        (self.repo / "README.md").write_text("base\n", encoding="utf-8")
        _git(self.repo, "add", "-A")
        _git(self.repo, "commit", "-q", "-m", "base")

    def tearDown(self):
        self._tmp.cleanup()

    def _run(self, *flags: str) -> subprocess.CompletedProcess:
        return subprocess.run(
            ["bash", "scripts/verify.sh", *flags],
            cwd=self.repo,
            capture_output=True,
            text=True,
            timeout=60,
        )

    def test_durability_change_without_fault_is_red(self):
        wal = self.repo / "crates" / "x" / "src" / "wal"
        wal.mkdir(parents=True)
        (wal / "mod.rs").write_text("// change\n", encoding="utf-8")
        p = self._run("--durability-check")
        self.assertEqual(p.returncode, 1, p.stdout + p.stderr)
        self.assertIn("Durability-relevante Pfade", p.stderr)

    def test_durability_change_with_fault_is_green(self):
        wal = self.repo / "crates" / "x" / "src" / "wal"
        wal.mkdir(parents=True)
        (wal / "mod.rs").write_text("// change\n", encoding="utf-8")
        p = self._run("--durability-check", "--fault")
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)

    def test_unrelated_change_is_green(self):
        (self.repo / "README.md").write_text("changed\n", encoding="utf-8")
        p = self._run("--durability-check")
        self.assertEqual(p.returncode, 0, p.stdout + p.stderr)


if __name__ == "__main__":
    unittest.main()
