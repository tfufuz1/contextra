"""Tests für tools/ctx.py."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import ctx  # noqa: E402


class CtxTest(unittest.TestCase):
    def test_jede_aktion_zeigt_auf_ein_vorhandenes_skript(self):
        for gruppe in ctx.AKTIONEN.values():
            for name, (rel, _) in gruppe.items():
                self.assertTrue((ctx.TOOLS / rel).is_file(), f"{name} -> {rel}")

    def test_aktionsnamen_sind_eindeutig(self):
        namen = [n for g in ctx.AKTIONEN.values() for n in g]
        self.assertEqual(len(namen), len(set(namen)))

    def test_sammelbefehle_nutzen_bekannte_aktionen(self):
        for schritt in ctx.CHECKS + ctx.DOKU:
            self.assertIsNotNone(ctx.befehl(schritt[0], schritt[1:]), schritt)

    def test_unbekannte_aktion(self):
        self.assertIsNone(ctx.befehl("gibt-es-nicht", []))


if __name__ == "__main__":
    unittest.main()
