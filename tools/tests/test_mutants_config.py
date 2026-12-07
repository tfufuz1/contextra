"""F4-08: Jeder -f-Pfad in mutants-guarantees.toml muss mindestens eine existierende Datei treffen."""

import glob
import re
import unittest
from pathlib import Path

_REPO = Path(__file__).resolve().parents[2]
_CFG = _REPO / "mutants-guarantees.toml"
_F_RE = re.compile(r'-f\s+"([^"]+)"')


def f_patterns(text: str) -> list[str]:
    return _F_RE.findall(text)


class MutantsConfigTest(unittest.TestCase):
    def test_every_f_path_matches_an_existing_file(self):
        pats = f_patterns(_CFG.read_text(encoding="utf-8"))
        self.assertTrue(pats, "keine -f-Pfade gefunden")
        missing = []
        for pat in pats:
            hits = [h for h in glob.glob(str(_REPO / pat), recursive=True) if Path(h).is_file()]
            if not hits:
                missing.append(pat)
        self.assertEqual(missing, [], "mutants-guarantees.toml verweist ins Leere")


if __name__ == "__main__":
    unittest.main()
