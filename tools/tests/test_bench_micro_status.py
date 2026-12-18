"""Status-Ableitung von bench_micro.py: INVALID-Messungen duerfen nie gruen sein."""

import sys
import unittest
from pathlib import Path

_TOOLS_DIR = Path(__file__).resolve().parents[1] / "bench"
sys.path.insert(0, str(_TOOLS_DIR))

import bench_micro  # noqa: E402
from bench_lib import grade_quality  # noqa: E402


class BenchMicroStatusTest(unittest.TestCase):
    def test_swap_thrashing_sample_is_invalid_and_red(self):
        # Gefaelschte Samples: aktives Swap-Thrashing (>= 256 Seiten) bei 100 C.
        quality, reasons, _ = grade_quality(
            {"swap_io_pages": 300, "temp_peak_c": 100.0},
            is_durability=False,
            durability_valid=True,
        )
        self.assertEqual(quality, "INVALID", reasons)
        self.assertEqual(bench_micro.resolve_step_status("PASS", quality), "INVALID")
        self.assertIn("INVALID", bench_micro.RED_STATUSES)

    def test_invalid_is_red_for_every_green_status(self):
        for status in ("PASS", "PARTIAL", "INFO"):
            self.assertEqual(bench_micro.resolve_step_status(status, "INVALID"), "INVALID", status)

    def test_already_red_status_is_kept(self):
        self.assertEqual(bench_micro.resolve_step_status("FAIL", "INVALID"), "FAIL")
        self.assertEqual(bench_micro.resolve_step_status("TIMEOUT", "INVALID"), "TIMEOUT")

    def test_degraded_and_clean_stay_pass(self):
        # B-1071: Spitze >= 88 C ist INVALID; Startwert >= 75 C nur DEGRADED.
        quality, _, _ = grade_quality({"temp_peak_c": 100.0}, is_durability=False, durability_valid=True)
        self.assertEqual(quality, "INVALID")
        quality, _, _ = grade_quality({"temp_start_c": 76.0, "temp_peak_c": 80.0}, is_durability=False, durability_valid=True)
        self.assertEqual(quality, "DEGRADED")
        self.assertEqual(bench_micro.resolve_step_status("PASS", quality), "PASS")
        self.assertEqual(bench_micro.resolve_step_status("PASS", "CLEAN"), "PASS")


if __name__ == "__main__":
    unittest.main()
