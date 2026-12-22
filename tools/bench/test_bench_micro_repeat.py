"""F-15: Jedes Profil von bench_micro wiederholt mindestens fünfmal."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bench_micro  # noqa: E402


class WiederholungenTest(unittest.TestCase):
    def test_jedes_profil_mindestens_fuenf(self):
        for name, prof in bench_micro.PROFILES.items():
            with self.subTest(profil=name):
                self.assertGreaterEqual(prof["repeat"], 5)


if __name__ == "__main__":
    unittest.main()
