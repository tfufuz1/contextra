"""F4-09: KNOWLEDGE.md hat ein Byte-Budget zusätzlich zum Zeilenbudget; Gate in verify.sh."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

_REPO = Path(__file__).resolve().parents[2]
_VERIFY = _REPO / "scripts" / "verify.sh"


class KnowledgeByteBudgetTest(unittest.TestCase):
    def _fixture(self, root: Path, knowledge: str) -> None:
        (root / "scripts").mkdir(parents=True)
        shutil.copy(_VERIFY, root / "scripts" / "verify.sh")
        (root / "AGENTS.md").write_text("# A\n", encoding="utf-8")
        (root / "CLAUDE.md").write_text("@AGENTS.md\n", encoding="utf-8")
        (root / "docs").mkdir()
        (root / "docs" / "SPEC.md").write_text("# S\n", encoding="utf-8")
        (root / "TASKS.md").write_text("# T\n", encoding="utf-8")
        (root / "PROGRESS.log").write_text("", encoding="utf-8")
        (root / "KNOWLEDGE.md").write_text(knowledge, encoding="utf-8")
        (root / "tools").mkdir()
        hyg = root / "tools" / "check_git_hygiene.sh"
        hyg.write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
        hyg.chmod(0o755)

    def _run(self, root: Path) -> subprocess.CompletedProcess:
        return subprocess.run(
            ["bash", "scripts/verify.sh", "--context-only"],
            cwd=root,
            capture_output=True,
            text=True,
            timeout=60,
            env={**os.environ},
        )

    def test_long_lines_within_line_budget_are_red(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self._fixture(root, ("x" * 1000 + "\n") * 25)  # 25 Zeilen, 25 000 Bytes
            p = self._run(root)
            self.assertEqual(p.returncode, 1, p.stdout + p.stderr)
            self.assertIn("Byte-Budget", p.stderr)

    def test_small_knowledge_passes_budget_gate(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self._fixture(root, "- K-001 kurz\n")
            p = self._run(root)
            self.assertNotIn("Byte-Budget", p.stderr, p.stderr)


if __name__ == "__main__":
    unittest.main()
