"""Statistik-, Criterion-, Plausibilitaets- und Vergleichsfunktionen."""

from __future__ import annotations

import csv
import hashlib
import json
import math
import re
import statistics
import subprocess
from collections import defaultdict
from pathlib import Path
from typing import Optional

from .hardware import FAST_FS_TYPES

NOISY_CV = 30.0
FSYNC_MIN_US = 20.0
SYNC_PAT = re.compile(r"(always_sync|fsync|durable_flush|sync_all|flush_file)", re.I)


def fmt_ns(ns: float) -> str:
    """Formatiert Nanosekunden lesbar (ns, us, ms, s)."""
    for unit, div in (("s", 1e9), ("ms", 1e6), ("us", 1e3)):
        if abs(ns) >= div:
            return f"{ns / div:.3g} {unit}"
    return f"{ns:.3g} ns"


def md_cell(val: object) -> str:
    """Escapet Pipes und Zeilenumbrueche fuer Markdown-Tabellenzellen."""
    return str(val).replace("|", "\\|").replace("\n", " ")


def mad(xs: list[float]) -> float:
    """Median Absolute Deviation."""
    if not xs:
        return 0.0
    m = statistics.median(xs)
    return statistics.median([abs(x - m) for x in xs])


def wilson(k: float, n: int, z: float = 1.96) -> tuple[float, float]:
    """Wilson-Konfidenzintervall (95 %) fuer einen Anteil k/n."""
    if n <= 0:
        return 0.0, 1.0
    p = k / n
    d = 1.0 + z * z / n
    c = (p + z * z / (2 * n)) / d
    h = z * math.sqrt(p * (1.0 - p) / n + z * z / (4 * n * n)) / d
    return max(0.0, c - h), min(1.0, c + h)


def criterion_collect(home: Path, target: str) -> list[dict]:
    """Liest alle Criterion new/estimates.json aus CRITERION_HOME."""
    rows: list[dict] = []
    if not home.is_dir():
        return rows
    for est in sorted(home.rglob("new/estimates.json")):
        try:
            d = json.loads(est.read_text(encoding="utf-8"))
            name = "/".join(est.relative_to(home).parts[:-2])
            row = {
                "benchmark": name,
                "target": target,
                "mean_ns": d["mean"]["point_estimate"],
                "median_ns": d["median"]["point_estimate"],
                "std_ns": d["std_dev"]["point_estimate"],
                "ci_low_ns": d["mean"]["confidence_interval"]["lower_bound"],
                "ci_high_ns": d["mean"]["confidence_interval"]["upper_bound"],
                "tp_elems": None,
                "tp_bytes": None,
            }
            bm = est.parent / "benchmark.json"
            if bm.exists():
                tp = json.loads(bm.read_text(encoding="utf-8")).get("throughput") or {}
                row["tp_elems"], row["tp_bytes"] = tp.get("Elements"), tp.get("Bytes")
            rows.append(row)
        except (OSError, KeyError, ValueError):
            continue
    return rows


def plausibility_flags(agg: list[dict], recall_steps: set[str], noisy_cv: float = NOISY_CV) -> None:
    """Haengt jedem aggregierten Criterion-Datensatz Messfehler-Hinweise an."""
    groups: dict = defaultdict(list)
    by_name = {(x["step"], x["benchmark"]): x for x in agg}
    for x in agg:
        x["flags"] = []
        if x["runs"] == 1:
            x["flags"].append("EINZELLAUF")
        elif x["cv_pct"] is not None and x["cv_pct"] > noisy_cv:
            x["flags"].append(f"NICHT BELASTBAR (CV {x['cv_pct']:.0f} %)")
        if SYNC_PAT.search(x["benchmark"]) and x["median_ns"] < FSYNC_MIN_US * 1000:
            x["flags"].append(f"SYNC<{FSYNC_MIN_US:g}us: kein wirksames fsync bzw. No-Op")
        if "recall" in x["benchmark"].lower() and x["step"] not in recall_steps:
            x["flags"].append("NUR_ZEIT: heisst Recall, exportiert aber keinen Recall")
        if "always_sync" in x["benchmark"]:
            for alt in ("manual_sync", "no_sync"):
                o = by_name.get((x["step"], x["benchmark"].replace("always_sync", alt)))
                if o and o["median_ns"] > x["median_ns"]:
                    x["flags"].append(f"PAARUNG: {alt} langsamer als always_sync (Messartefakt)")
                    o["flags"].append("PAARUNG: ohne Sync langsamer als mit Sync (Messartefakt)")
        m = re.match(r"^(.*[/_=])(\d+)$", x["benchmark"])
        if m:
            groups[(x["step"], m.group(1))].append((int(m.group(2)), x))

    for (_step, _g), items in groups.items():
        items.sort(key=lambda t: t[0])
        if len(items) < 3:
            continue
        p0, p1 = items[0][0], items[-1][0]
        if p0 <= 0 or p1 / p0 < 8:
            continue
        tps = [x["tp_elems"] for _, x in items]
        if not all(tps) or tps[-1] / tps[0] < 0.5 * (p1 / p0):
            continue
        meds = [x["median_ns"] for _, x in items]
        b = (meds[-1] - meds[0]) / (p1 - p0)
        a = meds[0] - b * p0
        share = max(0.0, min(1.0, a / meds[-1])) if meds[-1] > 0 else 0.0
        if max(meds) / min(meds) < 1.25 or share > 0.8:
            for _, x in items:
                x["flags"].append(
                    f"SETUP_DOMINIERT: Arbeit x{p1 / p0:.0f}, Zeit x{meds[-1] / meds[0]:.2f}, "
                    f"Fixanteil ~{share:.0%}: Bench misst Oeffnen/Schliessen, nicht die Last"
                )


def aggregate_criterion_rows(
    raw: list[dict],
    recall_steps: Optional[set[str]] = None,
    noisy_cv: float = NOISY_CV,
) -> list[dict]:
    """Aggregiert Einzel-Criterion-Laeufe zu Median, Min, Max, MAD und CV %."""
    if not raw:
        return []
    groups: dict = defaultdict(list)
    for r in raw:
        groups[(r["step"], r["benchmark"])].append(r)
    agg: list[dict] = []
    for (step, name), rs in sorted(groups.items()):
        meds = [x["median_ns"] for x in rs]
        means = [x["mean_ns"] for x in rs]
        med = statistics.median(meds)
        mean = statistics.mean(meds)
        cv = statistics.stdev(meds) / mean * 100.0 if len(meds) > 1 and mean > 0 else None
        last = rs[-1]
        parts = step.split("__")
        crate = parts[1] if len(parts) > 1 else step
        agg.append(
            {
                "crate": crate,
                "step": step,
                "benchmark": name,
                "runs": len(rs),
                "median_ns": med,
                "min_ns": min(meds),
                "max_ns": max(meds),
                "mad_ns": mad(meds),
                "cv_pct": cv,
                "skew": statistics.mean(means) / med if med > 0 else None,
                "tp_elems": last.get("tp_elems"),
                "tp_elems_s": (last["tp_elems"] / (med * 1e-9)) if last.get("tp_elems") and med > 0 else None,
                "tp_bytes_s": (last["tp_bytes"] / (med * 1e-9)) if last.get("tp_bytes") and med > 0 else None,
            }
        )
    plausibility_flags(agg, recall_steps or set(), noisy_cv=noisy_cv)
    return agg


def _load_telemetry_summary(run_dir: Path) -> dict[str, dict]:
    tf = run_dir / "telemetry.csv"
    if not tf.is_file():
        return {}
    out: dict[str, dict] = {}
    try:
        with open(tf, encoding="utf-8") as fh:
            for row in csv.DictReader(fh):
                step = row.get("schritt") or row.get("step") or ""
                if step:
                    out[step] = row
    except OSError:
        return {}
    return out


def scale_findings(d: dict, min_recall: float) -> tuple[dict, list[str]]:
    """Reine Auswertung der scale-100k-Ausgabe: (Metriken, Probleme). Jedes Problem macht den Schritt rot."""
    metrics: dict = {}
    problems: list[str] = []
    iv = d.get("intervals") or []
    if iv:
        last = iv[-1]
        metrics.update(docs_reached=last["docs_inserted"], insert_rate_last=last["insert_rate_docs_per_sec"],
                       search_p50_ns_last=last["search_p50_ns"], search_p99_ns_last=last["search_p99_ns"],
                       rss_mb_last=round(last["rss_bytes"] / 1048576, 1),
                       recall_at_10_last=last.get("recall_at_10"), settle_secs_last=last.get("settle_secs"),
                       hybrid_p50_ns_last=last.get("hybrid_p50_ns"), hybrid_p99_ns_last=last.get("hybrid_p99_ns"))
        if last.get("pss_anon_bytes"):
            metrics["pss_anon_mb_last"] = round(last["pss_anon_bytes"] / 1048576, 1)
        if isinstance(last.get("write_amplification"), (int, float)) and last["write_amplification"] > 0:
            metrics["write_amplification_last"] = round(float(last["write_amplification"]), 3)
    if d.get("data_fs_type") in FAST_FS_TYPES:
        problems.append(f"UNGUELTIG: scale-100k lief auf {d.get('data_fs_type')} statt Blockgeraet")
    # Exaktheit (D-38): eine Latenz vor dem Einschwingen des HNSW-Aufbaus ist keine Messung.
    unstable = [x["docs_inserted"] for x in iv if x.get("settled") is not True]
    if unstable:
        problems.append(f"Index nicht eingeschwungen bei {unstable}: Latenzen nicht belastbar")
    low = [(x["docs_inserted"], x.get("recall_at_10")) for x in iv
           if not isinstance(x.get("recall_at_10"), (int, float)) or x["recall_at_10"] < min_recall]
    if low:
        problems.append(f"Recall@10 fehlt oder unter {min_recall} bei {low}")
    nohyb = [x["docs_inserted"] for x in iv
             if not x.get("hybrid_p50_ns") or not x.get("hybrid_p99_ns")]
    if nohyb:
        problems.append(f"Hybrid-Messung fehlt bei {nohyb}")
    ro = d.get("reopen")
    if not ro:
        problems.append("Reopen-Messung fehlt")
    else:
        metrics.update(reopen_open_ms=ro.get("open_ms"), reopen_first_query_ms=ro.get("first_query_ms"),
                       reopen_hits=ro.get("hits"), reopen_recall_at_10=ro.get("recall_at_10"))
        if not ro.get("hits"):
            problems.append("Reopen: 0 Treffer")
        rr = ro.get("recall_at_10")
        if not isinstance(rr, (int, float)) or rr < min_recall:
            problems.append(f"Reopen: Recall@10 {rr} unter {min_recall}")
    if d.get("aborted_at_docs") or d.get("error"):
        problems.append(f"ABBRUCH bei {d.get('aborted_at_docs')}: {d.get('error')}")
    if not iv:
        problems.append("keine Intervalle")
    # Gueltigkeitsgruende des Laufs (Rust: gedrosselt, falsches Medium, Positivkontrolle verfehlt): nicht leer = rot.
    if "invalid_reasons" not in d or not isinstance(d.get("invalid_reasons"), list):
        problems.append("invalid_reasons fehlt: Gueltigkeit nicht pruefbar")
    elif d["invalid_reasons"]:
        problems.append("UNGUELTIG (scale-100k): " + "; ".join(str(x) for x in d["invalid_reasons"]))
    # Loeschnachweis (Phase erase): Positivkontrolle vor dem Loeschen und 0 Treffer danach sind Pflicht.
    erase = d.get("erase")
    if not isinstance(erase, dict):
        problems.append("Loeschphase fehlt: kein Loeschnachweis")
    else:
        felder = ("docs_erased", "found_before", "found_after")
        fehlend = [k for k in felder if not isinstance(erase.get(k), int) or isinstance(erase.get(k), bool)]
        if fehlend:
            problems.append(f"Loeschnachweis unvollstaendig, Felder fehlen: {', '.join(fehlend)}")
        else:
            n, fb, fa = erase["docs_erased"], erase["found_before"], erase["found_after"]
            metrics.update(erase_docs=n, erase_found_before=fb, erase_found_after=fa)
            if n < 1:
                problems.append("Loeschphase: 0 Dokumente geloescht")
            if fb < n:
                problems.append(f"Positivkontrolle fehlt: Suche fand vor dem Loeschen nur {fb} von {n} Dokumenten")
            if fa != 0:
                problems.append(f"Loeschnachweis verletzt: {fa} geloeschte Dokumente noch auffindbar")
    return metrics, problems


def git_state(root: Path) -> dict:
    """Commit, Dirty-Status und Pruefsumme der ungespeicherten Aenderungen eines Baums."""
    def git(*args: str) -> str:
        try:
            return subprocess.check_output(["git", *args], cwd=root, text=True, stderr=subprocess.DEVNULL)
        except (OSError, subprocess.SubprocessError):
            return ""

    commit = git("rev-parse", "--short", "HEAD").strip() or "nogit"
    status = git("status", "--porcelain", "--", ".", ":(exclude)evidence")
    diff = status + git("diff", "HEAD", "--", ".", ":(exclude)evidence") if status else ""
    return {"commit": commit, "dirty": bool(status),
            "diff_sha256": hashlib.sha256(diff.encode("utf-8", "replace")).hexdigest()[:16] if diff else ""}


def comparability_conflict(dir_a: Path, dir_b: Path) -> str:
    """Grund, warum zwei Laeufe nicht vergleichbar sind; leer, wenn kein Unterschied belegt ist."""
    def meta(d: Path) -> dict:
        try:
            return json.loads((d / "results.json").read_text(encoding="utf-8")).get("meta") or {}
        except (OSError, ValueError, AttributeError):
            return {}

    ma, mb = meta(dir_a), meta(dir_b)
    diff = [f"{k}: `{ma[k]}` gegen `{mb[k]}`" for k in ("host", "cpu", "rustc", "profil")
            if ma.get(k) and mb.get(k) and ma[k] != mb[k]]
    return "verschiedene Messbedingungen (" + "; ".join(diff) + ")" if diff else ""


def only_one_side(a: dict, b: dict) -> list:
    """Benchmarks ohne Gegenstueck werden benannt statt stillschweigend ausgelassen."""
    out = []
    for label, keys in (("Nur in A (in B nicht gemessen)", set(a) - set(b)), ("Nur in B (neu)", set(b) - set(a))):
        if keys:
            out += ["", f"**{label}: {len(keys)}**"] + [f"- `{k}`" for k in sorted(keys)]
    return out


def compare_bench_runs(
    dir_a: Path,
    dir_b: Path,
    out_md: Optional[Path] = None,
) -> tuple[int, str, dict]:
    """Vergleicht zwei Benchmark-Laeufe (3xMAD-Regressionsgate + Telemetrie-Pruefung)."""

    def _load(p: Path) -> dict[str, tuple[float, float, float, bool, str]]:
        f = p / "bench_results.csv"
        if not f.exists():
            return {}
        with open(f, encoding="utf-8") as fh:
            out = {}
            for r in csv.DictReader(fh):
                key = f"{r['crate']}/{r['benchmark']}"
                out[key] = (
                    float(r["median_ns"]),
                    float(r["cv_pct"]) if r.get("cv_pct") else 0.0,
                    float(r.get("mad_ns") or 0.0),
                    r.get("belastbar", "ja") == "ja",
                    r.get("step", ""),
                )
            return out

    ba = _load(dir_a)
    bb = _load(dir_b)
    ta = _load_telemetry_summary(dir_a)
    tb = _load_telemetry_summary(dir_b)

    conflict = comparability_conflict(dir_a, dir_b)
    if not conflict and not set(ba) & set(bb):
        conflict = "keine gemeinsamen Benchmarks (bench_results.csv fehlt oder ist leer)"
    if conflict:
        text = f"Vergleich nicht moeglich: {conflict}\n"
        if out_md is not None:
            out_md.parent.mkdir(parents=True, exist_ok=True)
            out_md.write_text(text, encoding="utf-8")
        return 2, text, {"compared": 0, "regressions": 0, "improvements": 0, "warnings": [conflict]}

    warnings: list[str] = []
    for label, tel in (("A", ta), ("B", tb)):
        degraded = [s for s, r in tel.items() if r.get("qualitaet") in ("UNGEPRUEFT", "DEGRADED", "INVALID")]
        if degraded:
            warnings.append(
                f"Lauf {label}: {len(degraded)} Schritt(e) mit Qualitaet UNGEPRUEFT/DEGRADED/INVALID ({', '.join(degraded[:5])})"
            )

    out = [
        "# Benchmark-Vergleich",
        "",
        f"- **Baseline A:** `{dir_a}`",
        f"- **Kandidat B:** `{dir_b}`",
        "",
        "Regressions-Gate: Fehler nur, wenn `Median_B > Median_A * 1.10` UND `Delta > 3 * max(MAD_A, MAD_B)` "
        "UND beide Messungen belastbar (`belastbar == ja`).",
        "",
    ]
    if warnings:
        out += ["**Telemetrie-Warnungen:**"] + [f"- {w}" for w in warnings] + [""]

    out += [
        "| Benchmark | A | B | Delta | 3xMAD | Urteil |",
        "|---|---:|---:|---:|---:|---|",
    ]
    regressions = 0
    improvements = 0
    compared = 0
    for k in sorted(set(ba) & set(bb)):
        compared += 1
        (ma, _cva, mada, oka, _sa) = ba[k]
        (mb, _cvb, madb, okb, _sb) = bb[k]
        d = (mb - ma) / ma * 100.0 if ma else 0.0
        m3 = 3.0 * max(mada, madb)
        if abs(d) <= 5.0 and abs(mb - ma) <= m3:
            continue
        if not (oka and okb):
            verdict = "NICHT BELASTBAR"
        elif mb > ma * 1.10 and (mb - ma) > m3:
            verdict = "REGRESSION"
            regressions += 1
        elif mb < ma * 0.90 and (ma - mb) > m3:
            verdict = "schneller"
            improvements += 1
        else:
            verdict = "im Rauschen"
        out.append(f"| `{k}` | {fmt_ns(ma)} | {fmt_ns(mb)} | {d:+.1f} % | {fmt_ns(m3)} | {verdict} |")

    out += ["", f"**Verglichene Benchmarks:** {compared} | **Schneller:** {improvements} | **Regressionen:** {regressions}"]
    out += only_one_side(ba, bb)
    text = "\n".join(out) + "\n"
    if out_md is not None:
        out_md.parent.mkdir(parents=True, exist_ok=True)
        out_md.write_text(text, encoding="utf-8")
    summary = {
        "compared": compared,
        "regressions": regressions,
        "improvements": improvements,
        "warnings": warnings,
    }
    return (1 if regressions else 0), text, summary
