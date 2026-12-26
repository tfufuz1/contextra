"""Tests fuer scale_findings (Skalierungsleiter: Recall, Einschwingen, Hybrid, Reopen)."""

import copy
import importlib.util
import sys
import unittest
from pathlib import Path

_TOOLS_DIR = Path(__file__).resolve().parents[1] / "bench"
if str(_TOOLS_DIR) not in sys.path:
    sys.path.insert(0, str(_TOOLS_DIR))
_SPEC = importlib.util.spec_from_file_location("contextra_bench_all", _TOOLS_DIR / "bench_all.py")
runner = importlib.util.module_from_spec(_SPEC)
sys.modules[_SPEC.name] = runner
_SPEC.loader.exec_module(runner)

GOOD = {
    "intervals": [{"docs_inserted": 30000, "insert_rate_docs_per_sec": 900.0, "search_p50_ns": 1000,
                   "search_p95_ns": 2000, "search_p99_ns": 3000, "rss_bytes": 104857600, "settled": True,
                   "settle_secs": 4.0, "recall_at_10": 0.95, "hybrid_p50_ns": 5000, "hybrid_p99_ns": 9000}],
    "reopen": {"open_ms": 10.0, "first_query_ms": 2.0, "hits": 10, "recall_at_10": 0.94},
    "aborted_at_docs": None, "error": None,
    "invalid_reasons": [],
    "erase": {"docs_erased": 100, "found_before": 100, "found_after": 0},
}


class ScaleFindingsTest(unittest.TestCase):
    def check(self, mutate, needle, min_recall=0.90):
        d = copy.deepcopy(GOOD)
        mutate(d)
        _, problems = runner.scale_findings(d, min_recall)
        self.assertTrue(any(needle in p for p in problems), problems)

    def test_gut(self):
        m, problems = runner.scale_findings(copy.deepcopy(GOOD), 0.90)
        self.assertEqual(problems, [])
        self.assertEqual(m["docs_reached"], 30000)
        self.assertEqual(m["reopen_hits"], 10)

    def test_recall_unter_grenze(self):
        self.check(lambda d: d["intervals"][0].update(recall_at_10=0.89), "Recall@10")

    def test_recall_grenze_ist_inklusiv_und_einstellbar(self):
        _, p = runner.scale_findings(copy.deepcopy(GOOD), 0.94)
        self.assertEqual(p, [])
        self.check(lambda d: None, "Recall@10", min_recall=0.96)

    def test_recall_fehlt(self):
        self.check(lambda d: d["intervals"][0].pop("recall_at_10"), "Recall@10")

    def test_reopen_recall_unter_grenze(self):
        self.check(lambda d: d["reopen"].update(recall_at_10=0.5), "Reopen: Recall")

    def test_nicht_eingeschwungen(self):
        self.check(lambda d: d["intervals"][0].update(settled=False), "eingeschwungen")

    def test_settled_fehlt(self):
        self.check(lambda d: d["intervals"][0].pop("settled"), "eingeschwungen")

    def test_hybrid_fehlt(self):
        self.check(lambda d: d["intervals"][0].pop("hybrid_p50_ns"), "Hybrid")

    def test_reopen_fehlt(self):
        self.check(lambda d: d.update(reopen=None), "Reopen-Messung fehlt")

    def test_reopen_null_treffer(self):
        self.check(lambda d: d["reopen"].update(hits=0), "0 Treffer")

    def test_abbruch(self):
        self.check(lambda d: d.update(aborted_at_docs=100, error="boom"), "ABBRUCH")

    def test_leer(self):
        _, p = runner.scale_findings({}, 0.90)
        self.assertTrue(p)

    def test_loeschnachweis_gut_ist_kein_problem(self):
        _, p = runner.scale_findings(copy.deepcopy(GOOD), 0.90)
        self.assertEqual(p, [])

    def test_found_after_ungleich_null_ist_fail(self):
        self.check(lambda d: d["erase"].update(found_after=3), "noch auffindbar")

    def test_positivkontrolle_verfehlt_ist_fail(self):
        self.check(lambda d: d["erase"].update(found_before=99), "Positivkontrolle")

    def test_loeschphase_fehlt_ist_fail(self):
        self.check(lambda d: d.update(erase=None), "Loeschphase fehlt")

    def test_loeschfeld_fehlt_ist_fail(self):
        self.check(lambda d: d["erase"].pop("found_after"), "found_after")

    def test_invalid_reasons_nicht_leer_ist_fail(self):
        self.check(lambda d: d.update(invalid_reasons=["gedrosselt"]), "UNGUELTIG")

    def test_invalid_reasons_fehlt_ist_fail(self):
        self.check(lambda d: d.pop("invalid_reasons"), "invalid_reasons fehlt")


if __name__ == "__main__":
    unittest.main()
