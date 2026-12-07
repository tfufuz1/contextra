"""Tests fuer Thermik-Wächter, feingranulare Stress-/Bench-Zerlegung und inkrementelle Berichte."""

from __future__ import annotations

import importlib.util
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

_TOOLS_DIR = Path(__file__).resolve().parents[1]
if str(_TOOLS_DIR) not in sys.path:
    sys.path.insert(0, str(_TOOLS_DIR))

_RUNNER_SPEC = importlib.util.spec_from_file_location(
    "contextra_bench_all", _TOOLS_DIR / "contextra_bench_all.py"
)
assert _RUNNER_SPEC and _RUNNER_SPEC.loader
runner = importlib.util.module_from_spec(_RUNNER_SPEC)
_RUNNER_SPEC.loader.exec_module(runner)

from bench_lib import proc  # noqa: E402


class ThermalGuardTest(unittest.TestCase):
    def test_thermal_abort_kills_process_after_three_hot_samples(self):
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / "proc.log"
            with (
                mock.patch.object(proc, "read_thermal_sensors", return_value={"cpu_temp_c": 103.0}),
                mock.patch.object(proc, "read_meminfo", return_value={"mem_available_mb": 4096.0}),
                open(log, "w") as fh,
            ):
                r = proc.run_proc_monitored(
                    [sys.executable, "-c", "import time; time.sleep(20)"],
                    Path(tmp),
                    {},
                    fh,
                    timeout=30,
                    sample_sensors=True,
                    thermal_abort_c=100.0,
                    allow_thermal_pause=False,
                )
            self.assertTrue(r.thermal_abort)
            self.assertEqual(r.temp_at_abort_c, 103.0)
            self.assertGreaterEqual(r.temp_peak_c or 0.0, 103.0)


class FineGrainedPlanAndReportsTest(unittest.TestCase):
    def _make_ctx(self, root: Path, outdir: Path, fine_grained: bool = True):
        args = SimpleNamespace(
            profil="laptop",
            only=None,
            bench=None,
            filter=None,
            repeat=None,
            no_adaptive_repeat=False,
            native=False,
            no_overflow_checks=False,
            tune=False,
            allow_dirty_env=False,
            allow_dirty_worktree=True,
            strict_gate=False,
            cool_target_c=82.0,
            cool_wait_sec=90.0,
            no_cooldown=True,
            stress_runner="cargo",
            stress_fast_build=True,
            cpu_affinity=None,
            allow_target_prune=False,
            quiet_wait_min=0.0,
            data_dir=None,
            fsync_min_us=20.0,
            mem_limit_gib=None,
            min_mem_avail_mb=1024.0,
            max_minuten=None,
            budget_file=None,
            no_fix_manifests=True,
            min_queries=200,
            core_stress_runs=2,
            include_ignored=False,
            stress_runs=None,
            loom_preemptions=None,
            fuzz_sekunden=None,
            gaps_ok=False,
            env=None,
            baseline=None,
            save_baseline=None,
            target_dir=str(root / "target"),
            jobs=1,
            min_free_gb=1.0,
            timeout_faktor=1.0,
            fine_grained=fine_grained,
            thermal_pause_c=93.0,
            thermal_abort_c=100.5,
        )
        ctx = runner.Ctx(root, outdir, args)
        (root / "crates" / "contextra-store").mkdir(parents=True, exist_ok=True)
        (root / "crates" / "contextra-store" / "Cargo.toml").write_text("[package]\nname='contextra-store'\n")
        (root / "crates" / "contextra-store" / "benches").mkdir(parents=True, exist_ok=True)
        bench_rs = root / "crates" / "contextra-store" / "benches" / "wal_bench.rs"
        bench_rs.write_text("use criterion::criterion_main;\ncriterion_main!(benches);\n")
        ctx.pkgs = {
            "contextra-store": {
                "dir": root / "crates" / "contextra-store",
                "features": {},
                "targets": [
                    {"name": "contextra_store", "kind": ["lib"], "req": [], "src": str(root / "crates" / "contextra-store" / "src" / "lib.rs")},
                    {"name": "wal_bench", "kind": ["bench"], "req": [], "src": str(bench_rs)},
                ],
            }
        }
        return ctx

    def test_fine_grained_stress_and_bench_dep_retention(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "repo"
            outdir = Path(tmp) / "out"
            (outdir / "logs").mkdir(parents=True, exist_ok=True)
            ctx = self._make_ctx(root, outdir, fine_grained=True)

            stress_steps = runner.expand_plan(ctx, {"stress"}, apply=False)
            names = [s.name for s in stress_steps]
            self.assertIn("stress_build__store", names)
            self.assertIn("stress__store__par_1", names)
            self.assertIn("stress__store__t1_2", names)

            bench_steps = runner.expand_plan(ctx, {"bench"}, apply=False)
            bnames = [s.name for s in bench_steps]
            self.assertIn("build__store__wal_bench", bnames)
            self.assertIn("bench__store__wal_bench", bnames)

            for s in stress_steps:
                s.status = "PASS"
            _, rows = runner.coverage_matrix(stress_steps, ["store"])
            self.assertEqual(rows[0][1], "PASS")

    def test_incremental_reports_persist_tests_and_metrics_before_final(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "repo"
            outdir = Path(tmp) / "out"
            (outdir / "logs").mkdir(parents=True, exist_ok=True)
            ctx = self._make_ctx(root, outdir, fine_grained=True)
            step = runner.Step("stress", "stress__store__par_1", crate="store")
            step.status = "PASS"
            step.metrics = {"tests": 12, "rot": 0}
            runner.put_data(
                outdir,
                "tests",
                step.name,
                [["contextra-store", "unit", "t1", "par#1:ok"]],
            )
            meta = {
                "commit": "abc1234",
                "commit_date": "2026-12-07",
                "branch": "main",
                "dirty": False,
                "lock_sha256": "deadbeef",
                "host": "test",
                "cpu": "test",
                "rustc": "rustc 1.89.0",
                "start": "2026-12-07T00:00:00+00:00",
                "duration_min": 0.1,
            }
            runner.write_reports(ctx, [step], meta, final=False)
            self.assertTrue((outdir / "tests.csv").exists())
            self.assertTrue((outdir / "metrics.csv").exists())
            self.assertTrue((outdir / "results.json").exists())


if __name__ == "__main__":
    unittest.main()
