import re
import json, sys, collections
def load(path, key):
    d = json.load(open(path)); ftbl = d["ftbl"]; agg = collections.Counter()
    for pp in d["pps"]:
        ctx = [ftbl[i] for i in pp["fs"] if re.search(r"contextra_(store|mvcc|ports|types|sys|sync)::", ftbl[i])][:1]
        k = ctx[0][:120] if ctx else (ftbl[pp["fs"][0]][:120] if pp["fs"] else "<none>")
        agg[k] += pp[key]
    return agg
a = load(sys.argv[1], "tbk"); b = load(sys.argv[2], "tbk"); n = int(sys.argv[3])
tot = sum((b[k]-a.get(k,0)) for k in b)/n
print(f"Blöcke je Einheit gesamt: {tot:.2f}")
rows = sorted(((b.get(k,0)-a.get(k,0))/n, k) for k in set(a)|set(b))[::-1]
for v,k in rows[:int(sys.argv[4]) if len(sys.argv)>4 else 15]:
    print(f"{v:9.2f}  {k}")
