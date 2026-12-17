#!/usr/bin/env python3
"""Erzeugt MANIFEST.md und PURIFY_REPORT.md aus restore/_scan.tmp (von epag_extract.py)."""
import os, ast, collections
R = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
manifest, bad, groups = ast.literal_eval(open(os.path.join(R, "restore", "_scan.tmp")).read())
meta = {}
for g, t, tg in groups: meta.setdefault(g, (t, tg))
m = ["# MANIFEST — extrahierte Dateien (Quarantäne)\n", "Spalten: Gruppe · Anker-Commit · Pfad im Anker · Zeilen · SHA-256 (12) · Pfad existiert im HEAD\n",
     "| Gruppe | Commit | Pfad | Zeilen | SHA-256 | im HEAD |", "|---|---|---|---|---|---|"]
for g, c, f, n, h, hh in sorted(manifest): m.append(f"| {g} | `{c}` | `{f}` | {n} | `{h}` | {'ja' if hh else 'nein'} |")
open(os.path.join(R, "restore", "MANIFEST.md"), "w").write("\n".join(m) + "\n")
agg = collections.defaultdict(collections.Counter); loc = collections.Counter(); files = collections.Counter()
for (g, c, f), cnt in bad:
    agg[g].update(cnt); files[g] += 1
for g, c, f, n, h, hh in manifest:
    if f.endswith(".rs") and "/tests/" not in f and "/benches/" not in f: loc[g] += n
keys = ["unwrap/expect", "panic!/todo!/unreachable!", "HashMap/HashSet (D-185)", "Wanduhr (SystemTime/Instant::now)", "tokio in Ring 0", "StorageEngine (Alt-API)", "unsafe", "serde_json::Value", "bio-Alt-Namen"]
p = ["# PURIFY-REPORT (statische Heuristik, Schritt 2 von EPAG)\n",
     "Reiner Textscan der Quarantäne-Dateien (ohne Tests/Benches). **Kein Compiler-Lauf, kein Clippy.** Treffer sind Arbeitsumfang für „Purify“, keine Fehlerdiagnose.\n",
     "## Summen je Gruppe\n", "| Gruppe | Titel | Prod-.rs | Zeilen | " + " | ".join(keys) + " |", "|---|---|---|---|" + "---|" * len(keys)]
for g in sorted(meta):
    p.append(f"| {g} | {meta[g][0]} | {files[g]} | {loc[g]} | " + " | ".join(str(agg[g][k]) for k in keys) + " |")
p += ["\n## Port-Kandidaten vs. Clean-Room (Entscheidungsregel des Dokuments)\n",
      "Heuristik: Datei **< 500 Zeilen**, kein `StorageEngine`, kein `tokio` → *Port-Kandidat*; sonst → *Clean-Room prüfen*. Ob eigene Property-/Referenztests existieren, ist je Modul manuell zu prüfen.\n",
      "| Gruppe | Datei | Zeilen | Einstufung | Auffälligkeiten |", "|---|---|---|---|---|"]
ln = {(g, c, f): n for g, c, f, n, h, hh in manifest}
for (g, c, f), cnt in sorted(bad, key=lambda x: x[0]):
    n = ln[(g, c, f)]
    verdict = "Port-Kandidat" if n < 500 and not cnt["StorageEngine (Alt-API)"] and not cnt["tokio in Ring 0"] else "Clean-Room prüfen"
    hits = ", ".join(f"{k}:{v}" for k, v in cnt.items() if v) or "–"
    p.append(f"| {g} | `{f.split('/')[-1]}` (`{c}`) | {n} | {verdict} | {hits} |")
open(os.path.join(R, "restore", "PURIFY_REPORT.md"), "w").write("\n".join(p) + "\n")
os.remove(os.path.join(R, "restore", "_scan.tmp"))
print("ok")
