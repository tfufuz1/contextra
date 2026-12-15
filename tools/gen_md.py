#!/usr/bin/env python3
import collections, glob, json, os, re, sys
OUT, REPO, SPEC, COMMIT = sys.argv[1:5]
ORDER = ["contextra-types","contextra-ports","contextra-sys","contextra-simd","contextra-crypto",
 "contextra-text","contextra-vector","contextra-graph","contextra-store","contextra-checkpoint",
 "contextra-infer-http","contextra-ingest","contextra-engine","contextra","contextra-mcp","contextra-cli",
 "contextra-testkit","contextra-bench","contextra-arch-tests","contextra-e2e","storebench","contextra-dev"]
meta = {}
for line in open(os.path.join(REPO,"docs","WORKSPACE_MAP.md"),encoding="utf-8"):
    if line.startswith("| `"):
        c=[x.strip() for x in line.strip().strip("|").split("|")]
        if len(c)>=7: meta[c[0].strip("`")]=dict(ring=c[1],reife=c[2],path=c[4].strip("`"))
rows=collections.defaultdict(list)
for f in glob.glob(os.path.join(OUT,"*.jsonl")):
    for l in open(f,encoding="utf-8"):
        r=json.loads(l); rows[r["krate"]].append(r)
os.makedirs(os.path.join(SPEC,"crates"),exist_ok=True)
allkeys=sorted(rows.keys(), key=lambda k:(ORDER.index(k) if k in ORDER else 99,k))
index=[]
totals=collections.Counter()
def fn_block(items, indent=""):
    return [indent+x["sig"] for x in items]
for k in allkeys:
    rs=sorted(rows[k], key=lambda r:(r["file"],r["line"]))
    c=collections.Counter(r["kind"] for r in rs)
    totals.update(c)
    m=meta.get(k,{})
    L=[f"# Crate `{k}`","",
       f"- Ring: {m.get('ring','–')} · Reife: {m.get('reife','–')} · Pfad: `{m.get('path','–')}`",
       f"- Items: {len(rs)} (struct {c['struct']}, enum {c['enum']}, union {c.get('union',0)}, trait {c['trait']}, type {c['type']}, impl {c['impl']}, fn {c['fn']})",
       ""]
    byfile=collections.OrderedDict()
    for r in rs: byfile.setdefault(r["file"],[]).append(r)
    for f,items in byfile.items():
        L+= [f"## `{f}`",""]
        i=0
        # Blöcke (impl/trait) mit ihren Methoden gruppieren
        blocks_seen=set()
        for it in items:
            if it["parent"]:  # Methode: wird unter ihrem Block ausgegeben
                continue
            if it["kind"] in ("impl","trait"):
                kids=[x for x in items if x["parent"]==it["sig"] and x["line"]>it["line"]]
                # Nachfolgende Methoden bis zum nächsten Block desselben Parents
                L.append(f"### L{it['line']} · {it['kind']} · `{it['name']}`")
                L.append("```rust")
                L.append(it["sig"] + " {")
                for kd in kids:
                    L.append("    "+kd["sig"])
                L.append("}")
                L.append("```")
                L.append("")
            elif it["kind"] in ("struct","enum","union","type"):
                mk=" · Makro-Template" if it.get("makro") else ""
                L.append(f"### L{it['line']} · {it['kind']} · `{it['name']}` · {it['vis']}{mk}")
                L.append("```rust"); L.append(it["sig"]); L.append("```"); L.append("")
            else:
                L.append(f"- L{it['line']} · {it['vis']} · `{it['sig']}`")
        L.append("")
    # Methoden, deren Block nicht erfasst wurde, als Liste
    path=os.path.join(SPEC,"crates",f"{k}.md")
    open(path,"w",encoding="utf-8").write("\n".join(L)+"\n")
    index.append((k,m.get("ring","–"),m.get("reife","–"),len(rs),c))
idx=["# Signaturen-Spezifikation Contextra","",
 f"- Quelle: `https://github.com/tfufuz1/contextra`, Commit `{COMMIT}`",
 f"- Erzeugt aus {sum(totals.values())} Deklarationen über {len(allkeys)} Crates.",
 "", "| Crate | Ring | Reife | Items | struct | enum | trait | type | impl | fn |","|---|---|---|---|---|---|---|---|---|---|"]
for k,ring,reife,n,c in index:
    idx.append(f"| [`{k}`](crates/{k}.md) | {ring} | {reife} | {n} | {c['struct']} | {c['enum']} | {c['trait']} | {c['type']} | {c['impl']} | {c['fn']} |")
idx+=["",f"**Summe:** struct {totals['struct']}, enum {totals['enum']}, trait {totals['trait']}, type {totals['type']}, impl {totals['impl']}, fn {totals['fn']}."]
open(os.path.join(SPEC,"README.md"),"w",encoding="utf-8").write("\n".join(idx)+"\n")
print("crates:",len(allkeys),"totals:",dict(totals))
