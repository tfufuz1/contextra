"""Integration tests for fine-grained CLI tools and hardened contextra_bench_all.py."""

import importlib.util
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

_TOOLS_DIR = Path(__file__).resolve().parents[1]
_REPO_ROOT = _TOOLS_DIR.parent

_RUNNER_SPEC = importlib.util.spec_from_file_location("contextra_bench_all", _TOOLS_DIR / "contextra_bench_all.py")
runner = importlib.util.module_from_spec(_RUNNER_SPEC)
sys.modules[_RUNNER_SPEC.name] = runner
_RUNNER_SPEC.loader.exec_module(runner)


class FineGrainedCliSmokeTest(unittest.TestCase):
    def test_all_tool_scripts_respond_to_help(self):
        scripts = [
            "bench_doctor.py",
            "bench_micro.py",
            "bench_scale.py",
            "bench_verify.py",
            "bench_compare.py",
            "contextra_bench_all.py",
        ]
        for sc in scripts:
            p = subprocess.run(
                [sys.executable, str(_TOOLS_DIR / sc), "--help"],
                cwd=_REPO_ROOT,
                capture_output=True,
                text=True,
                timeout=15,
            )
            self.assertEqual(p.returncode, 0, f"{sc} --help failed: {p.stderr}")
            self.assertTrue(p.stdout.strip(), f"{sc} --help produced empty output")

    def test_bench_compare_overview_on_synthetic_evidence(self):
        with tempfile.TemporaryDirectory() as td:
            ev = Path(td)
            run_dir = ev / "micro-20261201T000000Z-abc1234"
            run_dir.mkdir(parents=True)
            (run_dir / "results.json").write_text(
                json.dumps(
                    {
                        "meta": {"commit": "abc1234", "profil": "laptop", "duration_min": 1.2},
                        "steps": [
                            {"schritt": "bench__rank__rank_bench", "status": "PASS", "quality": "CLEAN"},
                            {"schritt": "bench__store__wal_bench", "status": "FAIL", "quality": "DEGRADED"},
                        ],
                    }
                ),
                encoding="utf-8",
            )
            p = subprocess.run(
                [sys.executable, str(_TOOLS_DIR / "bench_compare.py"), "--overview", str(ev)],
                cwd=_REPO_ROOT,
                capture_output=True,
                text=True,
                timeout=15,
            )
            self.assertEqual(p.returncode, 0, p.stderr)
            self.assertIn("micro-20261201T000000Z-abc1234", p.stdout)
            self.assertIn("abc1234", p.stdout)


class MasterRunnerHardeningTest(unittest.TestCase):
    def test_laptop_profile_exists_and_uses_safe_defaults(self):
        self.assertIn("laptop", runner.PROFILES)
        self.assertIn("eco", runner.PROFILES)
        self.assertTrue(runner.PROFILES["laptop"]["stress_fast_build"])
        self.assertEqual(runner.PROFILES["laptop"]["repeat"], 3)

    def test_resting_swap_does_not_block_without_strict_gate(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            (base / "repo").mkdir()
            outdir = base / "out"
            (outdir / "logs").mkdir(parents=True)
            args = SimpleNamespace(
                profil="laptop",
                repeat=1,
                native=False,
                no_overflow_checks=False,
                tune=False,
                allow_dirty_env=False,
                strict_gate=False,
                quiet_wait_min=0,
                fsync_min_us=20.0,
                jobs=None,
                data_dir=None,
                max_minuten=None,
            )
            ctx = SimpleNamespace(
                root=base / "repo",
                outdir=outdir,
                target_dir=base / "repo" / "target",
                data_dir=base / "data",
                args=args,
                prof=runner.PROFILES["laptop"],
                ncpu=8, profile_name="laptop", profile_reasons=[], min_mem_avail_mb=0, swap_thrash_limit=0, thermal_pause_c=95.0, thermal_abort_c=101.5, fine_grained=True, bench_granularity="benchmark", stress_granularity="run", deep_granularity="target",
                mem_total_mb=9900.0,
                nightly="nightly",
                fsync={},
                durability_valid=True,
                gate_blocked=False,
                smoke=False,
                env_invalid=[],
                env={},
                meta={"dirty": False, "lock_sha256": "abc"},
                pkgs={},
                mem_limit_mb=4096.0,
            )
            step = runner.Step("setup", "messumgebung", cargo=False)
            step.log = str(outdir / "logs" / "messumgebung.log")
            with mock.patch.object(runner, "wait_quiet", return_value=(True, 0.1)), \
                 mock.patch.object(runner, "swap_used_mb", return_value=900.0), \
                 mock.patch.object(runner, "probe_swap_activity", return_value={"active_thrashing": False, "swap_io_pages": 0}), \
                 mock.patch.object(runner, "fsync_probe", return_value={"append": {"median_us": 4500.0}}), \
                 mock.patch.object(runner, "fsync_is_effective", return_value=(True, "")), \
                 mock.patch.object(runner, "mount_info", return_value={"fstype": "ext4", "source": "/dev/nvme0n1p3", "options": ""}), \
                 mock.patch.object(runner, "sh", return_value="ondemand"):
                status, _detail = runner.step_messumgebung(ctx, step)
            self.assertEqual(status, "INFO")
            self.assertFalse(ctx.gate_blocked)

    def test_ensure_disk_preserves_debug_unless_allow_target_prune(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            tdir = base / "target"
            (tdir / "debug").mkdir(parents=True)
            (tdir / "debug" / "keep.txt").write_text("x", encoding="utf-8")
            (tdir / "miri").mkdir(parents=True)
            ctx = SimpleNamespace(
                root=base,
                target_dir=tdir,
                args=SimpleNamespace(min_free_gb=999999.0, allow_target_prune=False),
            )
            runner.ensure_disk(ctx)
            self.assertTrue((tdir / "debug").exists())
            self.assertFalse((tdir / "miri").exists())


if __name__ == "__main__":
    unittest.main()
