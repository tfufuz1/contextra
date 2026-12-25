"""Unit and integration tests for tools/bench/bench_overnight.py."""

import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

_TOOLS_DIR = Path(__file__).resolve().parents[1] / "bench"
_REPO_ROOT = _TOOLS_DIR.parents[1]
if str(_TOOLS_DIR) not in sys.path:
    sys.path.insert(0, str(_TOOLS_DIR))

import bench_overnight as overnight  # noqa: E402


class OvernightCliTest(unittest.TestCase):
    def test_help_and_dry_run_exit_zero(self):
        for flag in ("--help", "--dry-run"):
            p = subprocess.run(
                [sys.executable, str(_TOOLS_DIR / "bench_overnight.py"), flag],
                cwd=_REPO_ROOT,
                capture_output=True,
                text=True,
                timeout=15,
            )
            self.assertEqual(p.returncode, 0, f"{flag} failed: {p.stderr}")
            self.assertTrue(p.stdout.strip())


class OvernightResilienceTest(unittest.TestCase):
    def _base_args(self, tmp: Path, **overrides):
        parser = overnight.build_arg_parser()
        args = parser.parse_args(
            [
                "--root",
                str(tmp / "repo"),
                "--out-dir",
                str(tmp / "out"),
                "--data-dir",
                str(tmp / "data"),
                "--phases",
                "preflight,static",
                "--min-free-gb",
                "0.1",
                "--no-cooldown",
            ]
        )
        for k, v in overrides.items():
            setattr(args, k, v)
        return args

    def test_failed_phase_with_report_is_completed_with_findings_and_continues(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            (base / "repo").mkdir()
            args = self._base_args(base)

            calls = []

            class FakePopen:
                def __init__(self, cmd, cwd=None, stdout=None, stderr=None):
                    calls.append(cmd)
                    self.cmd = cmd

                def wait(self):
                    script = Path(self.cmd[1]).name
                    if script == "bench_doctor.py":
                        out_p = Path(self.cmd[self.cmd.index("--out") + 1])
                        out_p.parent.mkdir(parents=True, exist_ok=True)
                        out_p.write_text('{"fsync_effective": true, "recommendation": {"profile": "laptop"}}', encoding="utf-8")
                        return 0
                    if script == "bench_verify.py":
                        odir = Path(self.cmd[self.cmd.index("--out-dir") + 1])
                        odir.mkdir(parents=True, exist_ok=True)
                        (odir / "summary.md").write_text("# static findings\n", encoding="utf-8")
                        return 1  # rot, aber Unterbericht existiert
                    return 0

            with mock.patch.object(overnight, "_git_short_head", return_value="abc1234"), \
                 mock.patch.object(overnight.subprocess, "Popen", side_effect=FakePopen):
                rc = overnight.run_overnight(args)

            self.assertEqual(rc, 1)  # Befunde sind kein Erfolg, auch mit Unterbericht
            self.assertEqual(len(calls), 2)
            status = json.loads((base / "out" / "status.json").read_text(encoding="utf-8"))
            self.assertEqual(status["phases"][0]["status"], "PASS")
            self.assertEqual(status["phases"][1]["status"], "COMPLETED_WITH_FINDINGS")
            report = (base / "out" / "REPORT.md").read_text(encoding="utf-8")
            self.assertIn("preflight", report)
            self.assertIn("static", report)

    def test_resume_skips_completed_phases(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            (base / "repo").mkdir()
            outdir = base / "out"
            outdir.mkdir(parents=True)
            (outdir / "status.json").write_text(
                json.dumps(
                    {
                        "meta": {},
                        "phases": [
                            {"phase": "preflight", "status": "PASS", "sekunden": 1.0, "rc": 0, "report": "00_preflight/doctor.json", "detail": "ok"},
                        ],
                    }
                ),
                encoding="utf-8",
            )
            args = self._base_args(base, resume=str(outdir))
            calls = []

            class FakePopen:
                def __init__(self, cmd, cwd=None, stdout=None, stderr=None):
                    calls.append(Path(cmd[1]).name)
                    odir = Path(cmd[cmd.index("--out-dir") + 1])
                    odir.mkdir(parents=True, exist_ok=True)
                    (odir / "summary.md").write_text("# ok\n", encoding="utf-8")

                def wait(self):
                    return 0

            with mock.patch.object(overnight, "_git_short_head", return_value="abc1234"), \
                 mock.patch.object(overnight.subprocess, "Popen", side_effect=FakePopen):
                rc = overnight.run_overnight(args)

            self.assertEqual(rc, 0)
            self.assertEqual(calls, ["bench_verify.py"])

    def _resume(self, base, previous, popen_writes_report=True, rc_value=0):
        (base / "repo").mkdir()
        outdir = base / "out"
        outdir.mkdir(parents=True)
        (outdir / "status.json").write_text(json.dumps(previous), encoding="utf-8")
        calls = []

        class FakePopen:
            def __init__(self, cmd, cwd=None, stdout=None, stderr=None):
                calls.append(Path(cmd[1]).name)
                if popen_writes_report:
                    odir = Path(cmd[cmd.index("--out-dir") + 1])
                    odir.mkdir(parents=True, exist_ok=True)
                    (odir / "summary.md").write_text("# ok\n", encoding="utf-8")

            def wait(self):
                return rc_value

        with mock.patch.object(overnight, "_git_short_head", return_value="abc1234"), \
             mock.patch.object(overnight.subprocess, "Popen", side_effect=FakePopen):
            rc = overnight.run_overnight(self._base_args(base, resume=str(outdir)))
        return rc, calls

    _PRE = {"phase": "preflight", "status": "PASS", "sekunden": 1.0, "rc": 0, "report": "x", "detail": "ok"}

    def test_resume_repeats_phase_with_findings(self):
        with tempfile.TemporaryDirectory() as td:
            found = {"phase": "static", "status": "COMPLETED_WITH_FINDINGS", "sekunden": 1.0, "rc": 1,
                     "report": "01_static/summary.md", "detail": "rc=1"}
            _rc, calls = self._resume(Path(td), {"meta": {}, "phases": [self._PRE, found]})
            self.assertEqual(calls, ["bench_verify.py"])

    def test_stale_report_of_earlier_attempt_is_not_this_result(self):
        with tempfile.TemporaryDirectory() as td:
            stale = Path(td) / "out" / "01_static" / "summary.md"
            stale.parent.mkdir(parents=True)
            stale.write_text("# alt\n", encoding="utf-8")
            os.utime(stale, (1, 1))
            (Path(td) / "repo").mkdir()
            (Path(td) / "out" / "status.json").write_text(json.dumps({"meta": {}, "phases": [self._PRE]}))

            class FakePopen:
                def __init__(self, *a, **k):
                    pass

                def wait(self):
                    return 1

            with mock.patch.object(overnight, "_git_short_head", return_value="abc1234"), \
                 mock.patch.object(overnight.subprocess, "Popen", side_effect=FakePopen):
                rc = overnight.run_overnight(self._base_args(Path(td), resume=str(Path(td) / "out")))
            status = json.loads((Path(td) / "out" / "status.json").read_text(encoding="utf-8"))
            self.assertEqual(status["phases"][1]["status"], "FAIL")
            self.assertEqual(rc, 1)

    def test_resume_on_other_commit_is_refused(self):
        with tempfile.TemporaryDirectory() as td:
            with self.assertRaises(SystemExit):
                self._resume(Path(td), {"meta": {"commit": "alt0000"}, "phases": [self._PRE]})

    def test_budget_and_disk_guards_skip_cleanly(self):
        with tempfile.TemporaryDirectory() as td:
            base = Path(td)
            (base / "repo").mkdir()
            with mock.patch.object(overnight, "_git_short_head", return_value="abc1234"):
                args_budget = self._base_args(base, out_dir=str(base / "out_b"), max_hours=0.0)
                rc_b = overnight.run_overnight(args_budget)
                self.assertEqual(rc_b, 1)  # uebersprungene Phasen sind Luecken
                st_b = json.loads((base / "out_b" / "status.json").read_text(encoding="utf-8"))
                self.assertEqual([p["status"] for p in st_b["phases"]], ["SKIPPED_BUDGET", "SKIPPED_BUDGET"])

                args_disk = self._base_args(base, out_dir=str(base / "out_d"), min_free_gb=999999.0)
                rc_d = overnight.run_overnight(args_disk)
                self.assertEqual(rc_d, 1)
                st_d = json.loads((base / "out_d" / "status.json").read_text(encoding="utf-8"))
                self.assertEqual([p["status"] for p in st_d["phases"]], ["SKIPPED_DISK", "SKIPPED_DISK"])


if __name__ == "__main__":
    unittest.main()


class OvernightReportReferenceTest(unittest.TestCase):
    """M-04: Der Konsolidierungsbericht verweist nur auf Dateien, die es gibt."""

    _PATH_RE = re.compile(r"`(\d{2}_[\w-]+/[\w./-]+\.(?:md|csv|json|txt))`")

    def _report_paths(self, text: str) -> set[str]:
        return set(self._PATH_RE.findall(text))

    def test_failed_phase_without_report_is_not_referenced(self):
        meta = {
            "commit": "abc",
            "profil": "laptop",
            "duration_min": 1.0,
            "start": "2026-12-05T00:00:00Z",
        }
        phases = [
            {"phase": "static", "status": "FAIL", "sekunden": 1.0, "rc": 1,
             "report": "01_static/summary.md", "detail": "rc=1 (kein Unterbericht erzeugt)"},
            {"phase": "micro", "status": "FAIL", "sekunden": 1.0, "rc": 1,
             "report": "02_micro/summary.md", "detail": "rc=1 (kein Unterbericht erzeugt)"},
        ]
        with tempfile.TemporaryDirectory() as tmp:
            outdir = Path(tmp) / "overnight"
            outdir.mkdir()
            overnight._write_consolidated_report(outdir, outdir, meta, phases)
            text = (outdir / "REPORT.md").read_text(encoding="utf-8")
            for ref in self._report_paths(text):
                self.assertTrue((outdir / ref).is_file(), f"REPORT.md verweist ins Leere: {ref}")

    def test_existing_phase_report_is_still_referenced(self):
        meta = {"commit": "abc", "profil": "laptop", "duration_min": 1.0, "start": "2026-12-05T00:00:00Z"}
        phases = [
            {"phase": "static", "status": "PASS", "sekunden": 1.0, "rc": 0,
             "report": "01_static/summary.md", "detail": "ok"},
        ]
        with tempfile.TemporaryDirectory() as tmp:
            outdir = Path(tmp) / "overnight"
            (outdir / "01_static").mkdir(parents=True)
            (outdir / "01_static" / "summary.md").write_text("# static\n", encoding="utf-8")
            overnight._write_consolidated_report(outdir, outdir, meta, phases)
            text = (outdir / "REPORT.md").read_text(encoding="utf-8")
            self.assertIn("01_static/summary.md", text)
            for ref in self._report_paths(text):
                self.assertTrue((outdir / ref).is_file(), f"REPORT.md verweist ins Leere: {ref}")
