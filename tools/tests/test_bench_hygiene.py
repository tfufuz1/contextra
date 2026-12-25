"""B-1071: Messhygiene-Gates, jedes Gate einmal rot (R-12)."""
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bench"))
from bench_lib import grade_quality, hygiene  # noqa: E402


def _grade(summary):
    return grade_quality(summary, is_durability=False, durability_valid=True)


class HygieneGateTest(unittest.TestCase):
    def test_swap_one_page_invalid(self):
        self.assertEqual(_grade({"swap_io_pages": 1})[0], "INVALID")
        self.assertEqual(_grade({"swap_io_pages": 0})[0], "CLEAN")

    def test_turbo_on_degraded_and_unreadable_unproven(self):
        self.assertEqual(_grade({"amd_boost": True})[0], "DEGRADED")
        self.assertEqual(_grade({"intel_no_turbo": False})[0], "DEGRADED")
        self.assertEqual(_grade({"amd_boost": None, "intel_no_turbo": None})[0], "UNGEPRUEFT")
        self.assertEqual(_grade({"amd_boost": False})[0], "CLEAN")
        self.assertEqual(_grade({"intel_no_turbo": True})[0], "CLEAN")

    def test_thermal_limits(self):
        self.assertEqual(_grade({"temp_start_c": 74.9, "temp_peak_c": 87.9})[0], "CLEAN")
        self.assertEqual(_grade({"temp_start_c": 75.0})[0], "DEGRADED")
        self.assertEqual(_grade({"temp_peak_c": 88.0})[0], "INVALID")

    def test_profile_conflict_detected(self):
        self.assertTrue(hygiene.profile_thermal_conflicts(88.0, 98.5))
        self.assertEqual(hygiene.profile_thermal_conflicts(85.0, 95.0), [])

    def test_repetition_rule(self):
        self.assertIn("nicht entscheidungsfaehig", hygiene.repetition_gate(4))
        self.assertIsNone(hygiene.repetition_gate(5))
        self.assertIn("nicht entscheidungsfaehig", hygiene.repetition_gate(9, comparison=True))
        self.assertIsNone(hygiene.repetition_gate(10, comparison=True))

    def test_cgroup_memory_current(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertIsNone(hygiene.cgroup_memory_current(Path(d)))
            (Path(d) / "memory.current").write_text("4096\n")
            self.assertEqual(hygiene.cgroup_memory_current(Path(d)), 4096)

    def test_drop_page_cache_runs_and_reports_missing(self):
        with tempfile.NamedTemporaryFile() as f:
            f.write(b"x")
            f.flush()
            hygiene.drop_page_cache(Path(f.name))
        with self.assertRaises(OSError):
            hygiene.drop_page_cache(Path("/nonexistent/contextra"))


if __name__ == "__main__":
    unittest.main()


class ProfilThermikTest(unittest.TestCase):
    """B-1071: Profilgrenzen weichen die Hygiene-Grenzen 85/88 nicht auf."""

    def test_alle_profile_halten_hygienegrenzen(self):
        import bench_all
        for name, prof in bench_all.PROFILES.items():
            with self.subTest(profil=name):
                self.assertEqual(
                    hygiene.profile_thermal_conflicts(
                        prof.get("thermal_pause_c", hygiene.THERMAL_PAUSE_C),
                        prof.get("thermal_abort_c", hygiene.THERMAL_INVALID_C)), [])

    def test_aufgeweichtes_profil_ist_rot(self):
        self.assertTrue(hygiene.profile_thermal_conflicts(96.0, 102.0))


class SwapLimitTest(unittest.TestCase):
    def test_swap_limit_gate(self):
        self.assertEqual(hygiene.swap_limit_gate("0"), [])
        self.assertTrue(hygiene.swap_limit_gate("max"))  # rot: nicht begrenzt
        self.assertTrue(hygiene.swap_limit_gate(None))

    def test_cgroup_swap_max_liest_datei(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root / "a").mkdir()
            (root / "a" / "memory.swap.max").write_text("0\n")
            pc = root / "cg"
            pc.write_text("0::/a\n")
            self.assertEqual(hygiene.cgroup_swap_max(pc, root), "0")
            self.assertIsNone(hygiene.cgroup_swap_max(root / "fehlt", root))
