"""F4-09: Befristete Ausnahmen in deny.toml (TRANSITION E29) werden nach Ablauf rot."""

import datetime as dt
import re
import unittest
from pathlib import Path

_DENY = Path(__file__).resolve().parents[2] / "deny.toml"
_BIS_RE = re.compile(r"TRANSITION E29, bis (\d{4}-\d{2}-\d{2})")


def transition_dates(text: str) -> list[dt.date]:
    return [dt.date.fromisoformat(m) for m in _BIS_RE.findall(text)]


class DenyDeadlineTest(unittest.TestCase):
    def test_transition_entries_are_not_expired(self):
        dates = transition_dates(_DENY.read_text(encoding="utf-8"))
        self.assertTrue(dates, "keine TRANSITION-Fristen gefunden")
        today = dt.date.today()
        expired = sorted({d.isoformat() for d in dates if d < today})
        self.assertEqual(expired, [], "TRANSITION-Frist abgelaufen: Ausnahme entfernen oder Frist verlängern")


if __name__ == "__main__":
    unittest.main()
