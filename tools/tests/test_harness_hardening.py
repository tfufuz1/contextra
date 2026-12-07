"""Unit tests for WP-6 harness hardening (BX-14/15/19/21/22)."""

import importlib.util
import json
import os
import sys
import tempfile
import time
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

_TOOLS_DIR = Path(__file__).resolve().parents[1]
if str(_TOOLS_DIR) not in sys.path:
    sys.path.insert(0, str(_TOOLS_DIR))

_RUNNER_PATH = _TOOLS_DIR / "contextra_bench_all.py"
_SPEC = importlib.util.spec_from_file_location("contextra_bench_all", _RUNNER_PATH)
runner = importlib.util.module_from_spec(_SPEC)
sys.modules[_SPEC.name] = runner
_SPEC.loader.exec_module(runner)

from bench_lib import hardware, proc, testparse  # noqa: E402


class HeartbeatAndFinalMarkerTest(unittest.TestCase):
    def test_classify_run_state_distinguishes_running_dead_and_finished(self):
        with tempfile.TemporaryDirectory() as td:
            outdir = Path(td)
            self.assertEqual(runner.classify_run_state(outdir), "dead")

            runner.write_heartbeat(outdir, step_idx=2, step_name="stress__store", status="RUNNING", final=False)
            self.assertEqual(runner.classify_run_state(outdir, max_age_sec=60.0), "running")

            # Stale heartbeat -> dead
            hb_path = outdir / "heartbeat.json"
            hb = json.loads(hb_path.read_text())
            hb["epoch"] = time.time() - 300.0
            hb_path.write_text(json.dumps(hb))
            self.assertEqual(runner.classify_run_state(outdir, max_age_sec=60.0), "dead")

            # Fresh heartbeat with dead PID -> dead
            hb["epoch"] = time.time()
            hb["pid"] = 999_999_999
            hb_path.write_text(json.dumps(hb))
            self.assertEqual(runner.classify_run_state(outdir, max_age_sec=60.0), "dead")

            # final.json -> finished
            runner.write_final_marker(outdir, stop_reason="", exit_code=0)
            self.assertEqual(runner.classify_run_state(outdir), "finished")


class MemoryAndPsiTelemetryTest(unittest.TestCase):
    def test_read_memory_pressure_parses_some_and_full(self):
        with tempfile.TemporaryDirectory() as td:
            psi_path = Path(td) / "memory"
            psi_path.write_text(
                "some avg10=1.25 avg60=0.50 avg300=0.10 total=12345\n"
                "full avg10=0.25 avg60=0.05 avg300=0.00 total=678\n"
            )
            parsed = hardware.read_memory_pressure(psi_path)
            self.assertIsNotNone(parsed)
            self.assertEqual(parsed["some"]["avg10"], 1.25)
            self.assertEqual(parsed["some"]["total"], 12345)
            self.assertEqual(parsed["full"]["avg10"], 0.25)
            self.assertEqual(parsed["full"]["total"], 678)
            self.assertIsNone(hardware.read_memory_pressure(Path(td) / "missing"))

    def test_low_mem_avail_triggers_clean_abort_in_proc_monitor(self):
        with tempfile.TemporaryDirectory() as td:
            log = Path(td) / "proc.log"
            with open(log, "w") as fh:
                with mock.patch.object(proc, "read_meminfo", return_value={"mem_available_mb": 200.0}), \
                     mock.patch.object(proc, "read_thermal_sensors", return_value={"cpu_temp_c": 50.0}):
                    res = proc.run_proc_monitored(
                        [sys.executable, "-c", "import time; time.sleep(30)"],
                        Path(td),
                        dict(os.environ),
                        fh,
                        timeout=30,
                        min_mem_avail_mb=512.0,
                    )
            self.assertTrue(res.low_mem_abort)
            self.assertEqual(res.mem_avail_at_abort_mb, 200.0)

    def test_non_bench_step_records_telemetry_row(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            outdir = base / "out"
            (outdir / "logs").mkdir(parents=True)
            args = SimpleNamespace(
                profil="smoke", repeat=1, native=False, no_overflow_checks=False, tune=False,
                allow_dirty_env=False, quiet_wait_min=0, fsync_min_us=20.0, jobs=None,
                data_dir=None, max_minuten=None, timeout_faktor=1.0, min_mem_avail_mb=0.0,
                min_free_gb=0.0, target_dir=None, mem_limit_gib=None, env=None,
            )
            ctx = runner.Ctx(base, outdir, args)
            step = runner.Step("check", "check__dummy", py=lambda _c, _s: ("PASS", "ok"), cargo=False)
            runner.run_step(step, 0, ctx, {})
            self.assertEqual(step.status, "PASS")
            self.assertEqual(len(ctx.telemetry_rows), 1)
            self.assertEqual(ctx.telemetry_rows[0][0], "check__dummy")
            self.assertIsNotNone(step.telemetry.get("mem_avail_min_mb"))


class MemoryScopeOptionTest(unittest.TestCase):
    def test_build_memory_scope_cmd(self):
        cmd = runner.build_memory_scope_cmd(["tools/contextra_bench_all.py", "--profil", "laptop"], "6G", "0")
        self.assertEqual(
            cmd,
            [
                "systemd-run", "--user", "--scope",
                "-p", "MemoryMax=6G",
                "-p", "MemorySwapMax=0",
                "--", sys.executable, "tools/contextra_bench_all.py", "--profil", "laptop",
            ],
        )

    def test_maybe_reexec_respects_guard_and_missing_systemd_run(self):
        args = SimpleNamespace(memory_scope="6G", memory_swap_max="0")
        with mock.patch.dict(os.environ, {"CONTEXTRA_IN_MEMORY_SCOPE": "1"}):
            self.assertIsNone(runner.maybe_reexec_in_memory_scope(args, ["x.py"]))
        with mock.patch.dict(os.environ, {}, clear=False):
            os.environ.pop("CONTEXTRA_IN_MEMORY_SCOPE", None)
            with mock.patch("shutil.which", return_value=None):
                self.assertEqual(runner.maybe_reexec_in_memory_scope(args, ["x.py"]), 2)
            with mock.patch("shutil.which", return_value="/usr/bin/systemd-run"), \
                 mock.patch("subprocess.run", return_value=SimpleNamespace(returncode=0)) as m_run:
                self.assertEqual(runner.maybe_reexec_in_memory_scope(args, ["x.py", "--smoke"]), 0)
                called_cmd = m_run.call_args[0][0]
                self.assertEqual(called_cmd[:6], ["systemd-run", "--user", "--scope", "-p", "MemoryMax=6G", "-p"])


class NextestTimeoutCountTest(unittest.TestCase):
    def test_parse_nextest_and_make_stress_count_timeouts(self):
        sample_out = (
            "    Starting 2 tests across 1 binary\n"
            "        PASS [   0.100s] contextra-store::core fast_test\n"
            "     TIMEOUT [ 180.000s] contextra-store::core slow_test\n"
            "     Summary [ 180.100s] 2 tests run: 1 passed, 1 failed, 1 timed out\n"
        )
        nx = testparse.parse_nextest(sample_out)
        self.assertEqual(nx["timeouts"], [("contextra-store::core", "slow_test")])

        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            outdir = base / "out"
            (outdir / "logs").mkdir(parents=True)
            ctx = SimpleNamespace(
                root=base, outdir=outdir, target_dir=base / "target", env={}, ncpu=4,
                mem_limit_mb=4096.0, min_mem_avail_mb=0.0, heartbeat_cb=None, smoke=True,
                prof={"stress_runs": 1, "core_stress_runs": 1, "ignored": False},
                pkgs={"contextra-store": {"dir": base, "features": {}, "targets": [{"kind": ["test"], "name": "core", "required-features": []}]}},
                args=SimpleNamespace(
                    stress_runs=1, core_stress_runs=1, stress_runner="nextest",
                    stress_fast_build=False, include_ignored=False, timeout_faktor=1.0,
                    jobs=None,
                ),
            )
            step = runner.Step("stress", "stress__store", crate="contextra-store")
            step.log = str(outdir / "logs" / "stress.log")

            def fake_run_proc(cmd, _cwd, _env, fh, *_a, **_kw):
                if "--no-run" in cmd:
                    return SimpleNamespace(rc=0, timeout=False, mem_exceeded=False, low_mem_abort=False, user=0.0, sys=0.0, rss_mb=10.0)
                fh.write(sample_out)
                return SimpleNamespace(rc=100, timeout=False, mem_exceeded=False, low_mem_abort=False, user=0.1, sys=0.0, rss_mb=10.0)

            with mock.patch.object(runner, "run_proc", side_effect=fake_run_proc), \
                 mock.patch.object(runner, "test_targets", return_value=["--test", "core"]):
                status, detail = runner.make_stress("contextra-store")(ctx, step)
            self.assertEqual(status, "FAIL")
            self.assertEqual(step.metrics["timeouts"], 1)
            self.assertEqual(step.metrics["hangs"], 1)
            self.assertIn("1 Hang/Timeout/Crash", detail)


class DirtyWorktreeGuardTest(unittest.TestCase):
    def test_dirty_worktree_blocked_without_flag(self):
        err = runner.check_clean_worktree(dirty=True, allow_dirty_worktree=False)
        self.assertIsNotNone(err)
        self.assertIn("--allow-dirty-worktree", err)
        self.assertIsNone(runner.check_clean_worktree(dirty=True, allow_dirty_worktree=True))
        self.assertIsNone(runner.check_clean_worktree(dirty=False, allow_dirty_worktree=False))


if __name__ == "__main__":
    unittest.main()
