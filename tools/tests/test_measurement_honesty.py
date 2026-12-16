"""Qualitaetsstufe, Recall-Tabellen und Quellstand-Waechter des Orchestrators."""

import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "bench"))

import contextra_bench_all as runner  # noqa: E402
from bench_lib import testparse  # noqa: E402


def step(status="PASS", quality=""):
    s = runner.Step("bench", "bench__x__y")
    s.status, s.quality = status, quality
    return s


class HonestyTest(unittest.TestCase):
    def test_recall_table_is_parsed_and_loss_table_ignored(self):
        text = ("ef_search\tp50 (us)\tRecall@10\n10\t\t1.5\t\t0.6120\n50\t\t2.0\t\t0.9100\n\n"
                "Dimension\tReduction\tRecall@10 Loss\n128\t\t3.1x\t\t0.0100\n")
        rows = testparse.parse_recall_lines(text)
        self.assertEqual([(r["label"], r["recall"]) for r in rows], [("ef_search=10", 0.612), ("ef_search=50", 0.91)])

    def test_invalid_quality_turns_pass_red(self):
        for initial in ("PASS", "INFO", "PARTIAL"):
            s = step(status=initial, quality="INVALID")
            runner.apply_quality(s, ["Swap-Thrashing"])
            self.assertEqual(s.status, "FAIL", f"{initial} + INVALID must become FAIL")

    def test_reliability_follows_step_quality(self):
        for quality, want in (("CLEAN", "ja"), ("DEGRADED", "eingeschraenkt"), ("INVALID", "nein")):
            agg = [dict(step="bench__x__y", flags=[])]
            runner.apply_step_quality(agg, [step(quality=quality)])
            self.assertEqual(runner.belastbar(agg[0]), want, quality)

    def test_source_drift_invalidates_step(self):
        ctx = mock.Mock(source_fp="alt", root=Path("."))
        s = step()
        with mock.patch.object(runner, "source_fingerprint", return_value="neu"):
            runner.check_source_drift(s, ctx)
        self.assertEqual(s.status, "UNGUELTIG")


if __name__ == "__main__":
    unittest.main()
