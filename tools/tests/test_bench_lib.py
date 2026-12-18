"""Unit tests for tools/bench/bench_lib (telemetry, quality grading, atomic IO, stats, compare)."""

import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

_TOOLS_DIR = Path(__file__).resolve().parents[1] / "bench"
if str(_TOOLS_DIR) not in sys.path:
    sys.path.insert(0, str(_TOOLS_DIR))

import bench_lib  # noqa: E402


class HardwareHelpersTest(unittest.TestCase):
    def test_compute_safe_build_jobs(self):
        self.assertEqual(bench_lib.compute_safe_build_jobs(8, 9.0), 2)
        self.assertEqual(bench_lib.compute_safe_build_jobs(8, 3.0), 1)
        self.assertEqual(bench_lib.compute_safe_build_jobs(4, 32.0), 4)
        self.assertEqual(bench_lib.compute_safe_build_jobs(4, 0.0), 1)
        self.assertEqual(bench_lib.compute_safe_build_jobs(8, 32.0, max_cap=3), 3)

    def test_detect_recommended_profile(self):
        prof, reasons = bench_lib.detect_recommended_profile(9900.0, 2100.0, 8, 80.0)
        self.assertEqual(prof, "laptop")
        self.assertTrue(len(reasons) >= 2)

        prof_srv, _ = bench_lib.detect_recommended_profile(65536.0, 48000.0, 32, 45.0)
        self.assertEqual(prof_srv, "standard")

    def test_grade_quality_distinguishes_resting_swap_vs_thrashing(self):
        # Ruhender Swap (0 Seiten I/O) bleibt CLEAN mit Hinweis
        q, reasons, notes = bench_lib.grade_quality(
            {"swap_io_pages": 0, "swap_used_before_mb": 900.0, "temp_peak_c": 78.0, "load_before": 0.1, "governor": "ondemand"},
            is_durability=True,
            durability_valid=True,
        )
        self.assertEqual(q, "CLEAN")
        self.assertEqual(reasons, [])
        self.assertTrue(any("ruhender Desktop-Swap" in n for n in notes))

        # B-1071: schon wenige Swap-Seiten + Thermik >= 88 C -> INVALID
        q2, reasons2, _ = bench_lib.grade_quality(
            {"swap_io_pages": 12, "temp_peak_c": 90.0, "load_before": 0.1},
            is_durability=False,
            durability_valid=True,
        )
        self.assertEqual(q2, "INVALID")
        self.assertEqual(len(reasons2), 2)

        # Starkes Swap-Thrashing -> INVALID
        q3, _, _ = bench_lib.grade_quality(
            {"swap_io_pages": 512, "temp_peak_c": 70.0, "load_before": 0.1},
            is_durability=False,
            durability_valid=True,
        )
        self.assertEqual(q3, "INVALID")

        # Unwirksames fsync auf Durability-Crate -> INVALID
        q4, _, _ = bench_lib.grade_quality(
            {"swap_io_pages": 0, "temp_peak_c": 60.0, "load_before": 0.05},
            is_durability=True,
            durability_valid=False,
        )
        self.assertEqual(q4, "INVALID")

    def test_telemetry_window_delta(self):
        vm_seq = [
            {"pswpin": 100, "pswpout": 200, "pgmajfault": 10},
            {"pswpin": 105, "pswpout": 210, "pgmajfault": 14},
        ]
        mem_seq = [
            {"mem_total_mb": 9000.0, "mem_available_mb": 3000.0, "swap_total_mb": 4096.0, "swap_used_mb": 500.0},
            {"mem_total_mb": 9000.0, "mem_available_mb": 2600.0, "swap_total_mb": 4096.0, "swap_used_mb": 520.0},
        ]
        th_seq = [
            {"cpu_temp_c": 70.0, "nvme_temp_c": 38.0, "sensors": {}},
            {"cpu_temp_c": 81.0, "nvme_temp_c": 39.0, "sensors": {}},
        ]
        cpu_seq = [
            {"governor": "ondemand", "cur_mhz": 2100.0, "max_mhz": 3700.0, "amd_boost": True, "intel_no_turbo": None, "load1_per_cpu": 0.1, "ncpu": 8},
            {"governor": "ondemand", "cur_mhz": 2000.0, "max_mhz": 3700.0, "amd_boost": True, "intel_no_turbo": None, "load1_per_cpu": 0.2, "ncpu": 8},
        ]
        with mock.patch("bench_lib.hardware.read_vmstat", side_effect=vm_seq), \
             mock.patch("bench_lib.hardware.read_meminfo", side_effect=mem_seq), \
             mock.patch("bench_lib.hardware.read_thermal_sensors", side_effect=th_seq), \
             mock.patch("bench_lib.hardware.read_cpu_freq_info", side_effect=cpu_seq):
            tw = bench_lib.TelemetryWindow()
            tw.start()
            res = tw.finish(temp_peak_c=84.5, mem_avail_min_mb=2400.0)
        self.assertEqual(res["swap_in_pages"], 5)
        self.assertEqual(res["swap_out_pages"], 10)
        self.assertEqual(res["swap_io_pages"], 15)
        self.assertEqual(res["major_faults"], 4)
        self.assertEqual(res["temp_peak_c"], 84.5)
        self.assertEqual(res["mem_avail_min_mb"], 2400.0)


class AtomicAndCompareTest(unittest.TestCase):
    def test_write_atomic_replaces_content_without_leftover_tmp(self):
        with tempfile.TemporaryDirectory() as td:
            p = Path(td) / "sub" / "report.txt"
            bench_lib.write_atomic(p, "first\n")
            bench_lib.write_atomic(p, "second\n")
            self.assertEqual(p.read_text(encoding="utf-8"), "second\n")
            leftovers = [x.name for x in p.parent.iterdir() if ".tmp." in x.name]
            self.assertEqual(leftovers, [])

    def test_md_cell_escapes_pipes_and_newlines(self):
        self.assertEqual(bench_lib.md_cell("a | b\nc"), "a \\| b c")

    def test_compare_bench_runs_detects_regression_and_telemetry_warning(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            da = base / "a"
            db = base / "b"
            da.mkdir()
            db.mkdir()
            header = "crate,step,benchmark,laeufe,median_ns,min_ns,max_ns,mad_ns,cv_pct,mean_zu_median,durchsatz_elem_s,durchsatz_byte_s,belastbar,hinweise\n"
            (da / "bench_results.csv").write_text(
                header + "store,bench__store__wal,append,3,1000.0,990.0,1010.0,10.0,1.0,1.0,,,ja,\n",
                encoding="utf-8",
            )
            (db / "bench_results.csv").write_text(
                header + "store,bench__store__wal,append,3,1500.0,1480.0,1520.0,15.0,1.0,1.0,,,ja,\n",
                encoding="utf-8",
            )
            (db / "telemetry.csv").write_text(
                "schritt,status,qualitaet\nbench__store__wal,PASS,DEGRADED\n",
                encoding="utf-8",
            )
            rc, md, summary = bench_lib.compare_bench_runs(da, db, out_md=base / "cmp.md")
            self.assertEqual(rc, 1)
            self.assertEqual(summary["regressions"], 1)
            self.assertIn("REGRESSION", md)
            self.assertIn("DEGRADED/INVALID", md)
            self.assertTrue((base / "cmp.md").is_file())


class CargoPinRegressionTest(unittest.TestCase):
    """Befund B-1: lokale cargo-Version muss zum Pin passen (vorher wurde jede cargo akzeptiert)."""

    def test_exact_pin_matches(self):
        from bench_lib.workspace import cargo_version_matches_pin
        self.assertTrue(cargo_version_matches_pin("cargo 1.89.0 (c24e10642 2025-06-23)", "1.89.0"))
        self.assertTrue(cargo_version_matches_pin("cargo 1.89.0 (x)", "1.89"))

    def test_mismatch_is_rejected(self):
        from bench_lib.workspace import cargo_version_matches_pin
        self.assertFalse(cargo_version_matches_pin("cargo 1.70.0 (FAKE)", "1.89.0"))
        self.assertFalse(cargo_version_matches_pin("cargo 1.89.1 (x)", "1.89.0"))
        self.assertFalse(cargo_version_matches_pin("kein cargo", "1.89.0"))

    def test_non_numeric_pin_is_not_checked(self):
        from bench_lib.workspace import cargo_version_matches_pin
        self.assertTrue(cargo_version_matches_pin("cargo 1.70.0", "stable"))

    def test_ensure_local_toolchain_rejects_wrong_cargo(self):
        import os
        import stat
        from bench_lib.workspace import ensure_local_toolchain
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            (root / "rust-toolchain.toml").write_text('[toolchain]\nchannel = "1.89.0"\n')
            fake = root / "bin"
            fake.mkdir()
            cargo = fake / "cargo"
            cargo.write_text("#!/bin/sh\necho 'cargo 1.70.0 (FAKE)'\n")
            cargo.chmod(cargo.stat().st_mode | stat.S_IEXEC)
            with mock.patch("pathlib.Path.home", return_value=root):
                ok, info = ensure_local_toolchain(root, {"PATH": str(fake) + os.pathsep + "/usr/bin:/bin"})
            self.assertFalse(ok, info)
            self.assertIn("1.89.0", info)


class CgroupAndThrottlingTest(unittest.TestCase):
    def test_read_cgroup_limits_parses_cpu_quota_and_memory_max(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            proc_cg = base / "cgroup"
            proc_cg.write_text("0::/user.slice/iso.scope\n", encoding="utf-8")
            cg_root = base / "sys_cg"
            scope = cg_root / "user.slice" / "iso.scope"
            scope.mkdir(parents=True)
            (scope / "cpu.max").write_text("200000 100000\n", encoding="utf-8")
            (scope / "memory.max").write_text(str(3 * 1024 * 1024 * 1024) + "\n", encoding="utf-8")
            with mock.patch("os.nice", return_value=10), mock.patch("os.cpu_count", return_value=8):
                info = bench_lib.read_cgroup_limits(cgroup_proc_path=proc_cg, cgroup_fs_root=cg_root)
            self.assertEqual(info["cpu_quota_cpus"], 2.0)
            self.assertEqual(info["cgroup_memory_max_mb"], 3072.0)
            self.assertEqual(info["nice_level"], 10)
            self.assertEqual(info["ncpu"], 8)

    def test_grade_quality_marks_throttled_run_degraded(self):
        q, reasons, _ = bench_lib.grade_quality(
            {"swap_io_pages": 0, "cpu_quota_cpus": 2.0, "ncpu": 8, "nice_level": 10},
            is_durability=False,
            durability_valid=True,
        )
        self.assertEqual(q, "DEGRADED")
        self.assertTrue(any("CPU-Quota" in r for r in reasons), reasons)
        self.assertTrue(any("nice=10" in r for r in reasons), reasons)


if __name__ == "__main__":
    unittest.main()
