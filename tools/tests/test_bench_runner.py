"""WP-6B: Unit tests for bench_all.py (path sanitization, signals, banner, jobs, D-01)."""

import importlib.util
import json
import os
import signal
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

_PATH = Path(__file__).resolve().parents[1] / "bench" / "bench_all.py"
_SPEC = importlib.util.spec_from_file_location("contextra_bench_all", _PATH)
runner = importlib.util.module_from_spec(_SPEC)
sys.modules[_SPEC.name] = runner
_SPEC.loader.exec_module(runner)


def _make_mock_ctx(tmpdir: Path, repo_root: Path):
    outdir = tmpdir / "evidence" / "bench-test"
    (outdir / "logs").mkdir(parents=True, exist_ok=True)
    args = SimpleNamespace(
        profil="standard",
        repeat=1,
        native=False,
        no_overflow_checks=False,
        tune=False,
        allow_dirty_env=False,
        quiet_wait_min=0,
        fsync_min_us=20.0,
        jobs=None,
        data_dir=None,
        max_minuten=None,
    )
    meta = {
        "commit": "abc1234",
        "commit_date": "2026-12-01",
        "branch": "main",
        "dirty": False,
        "lock_sha256": "deadbeef12345678",
        "host": "linux",
        "cpu": "test-cpu",
        "rustc": "rustc 1.89.0",
        "start": "2026-12-01T00:00:00+00:00",
        "duration_min": 0.1,
        "argv": f"{repo_root}/tools/bench/bench_all.py",
    }
    ctx = SimpleNamespace(
        root=repo_root,
        outdir=outdir,
        target_dir=repo_root / "target",
        data_dir=tmpdir / "data",
        args=args,
        prof={"repeat": 1},
        ncpu=4,
        profile_name="standard", profile_reasons=[], fine_grained=False, bench_granularity="auto",
        stress_granularity="run", deep_granularity="target",
        mem_total_mb=16384.0,
        nightly="nightly",
        fsync={"overwrite": {"median_us": 25.0}},
        durability_valid=True,
        gate_blocked=False,
        smoke=False,
        env_invalid=[],
        env={},
        meta=meta,
        pkgs={},
        mem_limit_mb=0.0, min_mem_avail_mb=0, swap_thrash_limit=0, thermal_pause_c=95.0, thermal_abort_c=101.5,
    )
    return ctx


class SanitizePathsTest(unittest.TestCase):
    def test_repo_inside_home_maps_to_repo_and_other_home_to_home(self):
        fake_home = Path("/home/testuser")
        fake_repo = fake_home / "Projekte" / "contextra"
        raw = (
            f"repo={fake_repo}/crates/contextra-store/src/lib.rs "
            f"home={fake_home}/.cargo/bin/cargo"
        )
        out = runner.sanitize_paths(raw, fake_repo, home=fake_home)
        self.assertNotIn("/home/testuser", out)
        self.assertEqual(
            out,
            "repo=<REPO>/crates/contextra-store/src/lib.rs home=<HOME>/.cargo/bin/cargo",
        )

    def test_reports_env_and_failures_contain_no_home_paths(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            fake_home = base / "home" / "testuser"
            fake_repo = fake_home / "contextra"
            fake_repo.mkdir(parents=True)
            ctx = _make_mock_ctx(base, fake_repo)
            step1 = runner.Step("setup", "env_check", [str(fake_repo / "bin" / "tool")])
            step1.status = "PASS"
            step1.detail = f"checked {fake_home}/.rustup"
            step2 = runner.Step("check", "clippy", [str(fake_home / ".cargo" / "bin" / "cargo")])
            step2.status = "FAIL"
            step2.detail = f"failed in {fake_repo}/crates/contextra-store"
            log_file = ctx.outdir / "logs" / "clippy.log"
            log_file.write_text(f"error at {fake_repo}/src/main.rs and {fake_home}/.cargo\n")
            step2.log = str(log_file)

            with mock.patch.object(Path, "home", return_value=fake_home):
                runner.write_env(ctx)
                runner.write_reports(ctx, [step1, step2], ctx.meta, final=True)
                runner.write_failures(ctx, [step1, step2])

            for fname in ("env.txt", "results.json", "results.csv", "summary.md", "failures.md"):
                content = (ctx.outdir / fname).read_text()
                self.assertNotIn(str(fake_home), content, f"{fname} leaked fake home path")
                self.assertNotIn(str(fake_repo), content, f"{fname} leaked fake repo path")


class IncompleteBannerTest(unittest.TestCase):
    def test_banner_present_when_not_final_or_aborted_and_absent_when_clean(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            (base / "repo").mkdir(parents=True, exist_ok=True)
            ctx = _make_mock_ctx(base, base / "repo")
            s_pass = runner.Step("setup", "a")
            s_pass.status = "PASS"
            s_pend = runner.Step("build", "b")
            s_pend.status = "PENDING"

            runner.write_reports(ctx, [s_pass, s_pend], dict(ctx.meta), final=False)
            summary_mid = (ctx.outdir / "summary.md").read_text()
            self.assertIn("UNVOLLSTAENDIG", summary_mid)

            meta_aborted = dict(ctx.meta, abbruchgrund="Abbruch durch Signal SIGTERM")
            runner.finalize_pending_steps([s_pass, s_pend], meta_aborted["abbruchgrund"])
            runner.write_reports(ctx, [s_pass, s_pend], meta_aborted, final=True)
            summary_abort = (ctx.outdir / "summary.md").read_text()
            self.assertIn("UNVOLLSTAENDIG", summary_abort)
            self.assertIn("Abbruch durch Signal SIGTERM", summary_abort)

            runner.write_reports(ctx, [s_pass], dict(ctx.meta), final=True)
            summary_clean = (ctx.outdir / "summary.md").read_text()
            self.assertNotIn("UNVOLLSTAENDIG", summary_clean)


class SignalFinalizationTest(unittest.TestCase):
    def test_finalize_pending_steps_marks_abgebrochen(self):
        s_done = runner.Step("setup", "done")
        s_done.status = "PASS"
        s_wait = runner.Step("bench", "wait")
        runner.finalize_pending_steps([s_done, s_wait], "Abbruch durch Signal SIGTERM")
        self.assertEqual(s_done.status, "PASS")
        self.assertEqual(s_wait.status, "ABGEBROCHEN")
        self.assertEqual(s_wait.detail, "Abbruch durch Signal SIGTERM")

    def test_sigterm_handler_raises_signal_abort(self):
        saved = runner.install_signal_handlers()
        try:
            with self.assertRaises(runner._SignalAbort) as cm:
                os.kill(os.getpid(), signal.SIGTERM)
            self.assertEqual(cm.exception.signame, "SIGTERM")
        finally:
            for sig, old_handler in saved:
                signal.signal(sig, old_handler)


class BuildJobsTest(unittest.TestCase):
    def test_compute_safe_build_jobs(self):
        self.assertEqual(runner.compute_safe_build_jobs(8, 9.0), 2)
        self.assertEqual(runner.compute_safe_build_jobs(8, 3.0), 1)
        self.assertEqual(runner.compute_safe_build_jobs(4, 32.0), 4)
        self.assertEqual(runner.compute_safe_build_jobs(4, 0.0), 1)


class D01FsyncGateTest(unittest.TestCase):
    def test_ineffective_fsync_never_sets_allow_fast_fs(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            (base / "repo").mkdir(parents=True, exist_ok=True)
            ctx = _make_mock_ctx(base, base / "repo")
            ctx.env.pop("CONTEXTRA_BENCH_ALLOW_FAST_FS", None)
            step = runner.Step("setup", "messumgebung", cargo=False)
            step.log = str(ctx.outdir / "logs" / "messumgebung.log")
            with mock.patch.object(runner, "wait_quiet", return_value=(True, 0.1)), \
                 mock.patch.object(runner, "swap_used_mb", return_value=0.0), \
                 mock.patch.object(runner, "fsync_probe", return_value={"overwrite": {"median_us": 1.0}}), \
                 mock.patch.object(runner, "fsync_is_effective", return_value=(False, "tmpfs/no-op")), \
                 mock.patch.object(runner, "mount_info", return_value={"fstype": "tmpfs", "source": "tmpfs", "options": ""}), \
                 mock.patch.object(runner, "sh", return_value=""):
                runner.step_messumgebung(ctx, step)
            self.assertFalse(ctx.durability_valid)
            self.assertNotIn("CONTEXTRA_BENCH_ALLOW_FAST_FS", ctx.env)


class CoverageCompletenessTest(unittest.TestCase):
    def test_post_storebench_fails_on_inconsistent_build(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            (base / "repo").mkdir(parents=True, exist_ok=True)
            ctx = _make_mock_ctx(base, base / "repo")
            out_json = base / "sb.json"
            out_json.write_text(json.dumps({
                "corpus_chunks": 10000,
                "contextra": {
                    "cold_start_total_ms": {
                        "status": "nicht_gemessen",
                        "reason": "Aufbau inkonsistent: missing.csg",
                        "evidence_dir": "target/reports/storebench-fail-consistency-1",
                    },
                },
            }), encoding="utf-8")
            step = runner.Step("harness", "harness_storebench", env={"_STOREBENCH_OUT": str(out_json)})
            runner.post_storebench(step, "", ctx, 0)
            self.assertTrue(step.force_fail)
            self.assertIn("Aufbau inkonsistent", step.detail)

    def test_post_r1_measure_requires_wal_rest_when_flagged(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            (base / "repo").mkdir(parents=True, exist_ok=True)
            ctx = _make_mock_ctx(base, base / "repo")
            out_json = base / "r1.json"
            out_json.write_text(json.dumps({"docs": 1000, "wal_rest_bytes": 0, "metrics": []}), encoding="utf-8")
            step = runner.Step(
                "harness",
                "harness_r1_measure_wal_rest",
                env={"_R1_OUT": str(out_json), "_R1_EXPECT_WAL_REST": "1"},
            )
            runner.post_r1_measure(step, "", ctx, 0)
            self.assertTrue(step.force_fail)
            self.assertIn("wal_rest_bytes=0", step.detail)

    def test_step_fetch_detects_stale_cargo_lock_immediately(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            (base / "repo").mkdir(parents=True, exist_ok=True)
            ctx = _make_mock_ctx(base, base / "repo")
            step = runner.Step("setup", "cargo_fetch")
            step.log = str(ctx.outdir / "logs" / "cargo_fetch.log")
            err = "error: the lock file /repo/Cargo.lock needs to be updated but --locked was passed to prevent this\n"
            with mock.patch.object(runner, "capture", return_value=(101, "", err)) as m_cap, \
                 mock.patch.object(runner, "run_proc") as m_run:
                status, detail = runner.step_fetch(ctx, step)
            self.assertEqual(status, "FAIL")
            self.assertIn("Cargo.lock", detail)
            self.assertEqual(m_cap.call_args[0][0], ["cargo", "fetch", "--offline", "--locked"])
            m_run.assert_not_called()

    def test_harness_storebench_crash_acks_meets_min_acked(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            (base / "repo").mkdir(parents=True, exist_ok=True)
            for profile in ("laptop", "standard"):
                ctx = _make_mock_ctx(base, base / "repo")
                ctx.profile_name = profile
                ctx.smoke = False
                ctx.pkgs = {"storebench": {"dir": base / "repo" / "tools" / "storebench", "features": set(), "targets": []}}
                ctx.args.only = "storebench"
                ctx.args.bench = None
                ctx.args.filter = None
                ctx.args.deep = False
                ctx.args.no_deep = True
                ctx.args.include_ignored = False
                ctx.args.stress_runs = 1
                ctx.args.core_stress_runs = 1
                ctx.args.fuzz_sekunden = 5
                ctx.args.loom_preemptions = 2
                ctx.args.min_queries = 10
                ctx.args.min_recall = 0.5
                ctx.args.no_fix_manifests = True
                ctx.args.stress_runner = "cargo"
                ctx.args.budget_file = None
                ctx.prof = {"repeat": 1, "ladder": [], "smoke": False}
                steps = runner.expand_plan(ctx, {"harness"}, apply=False)
                sb = next(s for s in steps if s.name == "harness_storebench")
                cmd = sb.cmd
                cycles = int(cmd[cmd.index("--crash-cycles") + 1])
                acks = int(cmd[cmd.index("--crash-acks") + 1])
                expected_mean = cycles * (1 + acks) / 2.0
                self.assertGreaterEqual(expected_mean, runner.CRASH_MIN_ACKED)


if __name__ == "__main__":
    unittest.main()
