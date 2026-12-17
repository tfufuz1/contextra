#!/usr/bin/env python3
"""EPAG Schritt 1 (Extract) + Purify-Scan. Reproduzierbar: python3 restore/tools/epag_extract.py
Zieht Dateien aus verifizierten Git-Ankern in restore/quarantine/ (NIE nach crates/),
erzeugt pfadbegrenzte Patches, MANIFEST.md und PURIFY_REPORT.md."""
import subprocess, re, hashlib, os, sys, collections
R = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
Q = os.path.join(R, "restore", "quarantine"); P = os.path.join(R, "restore", "patches")
def git(*a, check=False):
    r = subprocess.run(["git", "-C", R, *a], capture_output=True)
    return r.stdout
def tree(c, spec):
    return [l for l in git("ls-tree", "-r", "--name-only", c, "--", spec).decode().splitlines() if l]
def last_alive(path):  # letzter Commit VOR der Löschung (Kategorie C)
    d = git("log", "--all", "--diff-filter=D", "-1", "--format=%H", "--", path).decode().strip()
    return d + "^" if d else None
C9 = "crates/contextra-"
# (gruppe, titel, ziel, [(commit, [pfadspecs], regex|None)])
G = [
("01-hyperedges", "Hyperkanten / n-äre Relationen", "contextra-graph (graph-hyperedges)", [
  ("ba8a1832b", ["archiv/v0/crates/contextra-graph/src/csr/graph_write.rs", "archiv/v0/crates/contextra-graph/src/csr/inner.rs"], None)]),
("02-deletion-proof", "Ed25519 DeletionProof v3/v4, TLV-Kanon, Revocation-Log", "contextra-crypto (deletion-proof)", [
  ("ea157f1cb", [C9+"crypto/src/deletion_proof", C9+"crypto/src/deletion_proof.rs", C9+"crypto/src/deletion_proof_typestate.rs",
                 C9+"crypto/src/revocation_log.rs", C9+"crypto/src/canonical.rs", C9+"crypto/src/audit_chain.rs", C9+"crypto/src/anti_tamper.rs"], None),
  ("ea157f1cb", [C9+"crypto/tests"], r"(deletion_proof|proof_|ed25519_proof|revocation|canon_claims|mutants_deletion|kv_revocation|p04)")]),
("03-wal-hmac", "WAL-HMAC-Kette & Vollständigkeitsprüfung", "contextra-crypto + contextra-store (wal-hmac)", [
  ("b44620591", [C9+"crypto/src/chain.rs", C9+"crypto/src/header.rs", C9+"crypto/src/aead.rs"], None),
  ("be04a41a5", [C9+"crypto/src/wal_crypto.rs", C9+"crypto/src/crypto.rs", C9+"store/src/wal/encode.rs", C9+"store/src/wal/replay.rs"], None),
  ("e86159566", [C9+"crypto/src/kdf.rs", C9+"crypto/tests/rfc_vectors.rs", C9+"crypto/tests/wp32_spec_tests.rs"], None)]),
("04-crypto-shred-mlock", "Scope-DEK CryptoShred (SSTable v5) & mlock-Vault", "contextra-store (crypto-shred) + contextra-sys", [
  ("5eb77c97d", [C9+"store/src/compaction/engine.rs", C9+"store/src/format/openable.rs", C9+"store/src/sstable", C9+"store/src/wal/replay.rs",
                 C9+"store/tests/sstable_scope_encryption.rs", C9+"types/src/error.rs", C9+"types/src/error_dto.rs"], r"(builder|reader|witness|engine|openable|replay|scope_encryption|error)"),
  ("4e4d6e915", [C9+"sys/src/mlock.rs", C9+"sys/src/vault.rs", C9+"sys/tests/mlock_vault_status.rs"], None)]),
("05-maintenance-decay", "Maintenance, Decay & Konsolidierungs-Schleife", "contextra-engine (decay, consolidation)", [
  ("ce6505785", [C9+"cognition/src/maintenance_scheduler.rs"], None),
  ("fed037d62", [C9+"engine/src/collection/maintenance.rs"], None),
  ("6d35858ff", ["crates/memfuse-db"], r"(thermostat|sleep_cycle|reap|consolid|decay|maintenance)")]),
("06-edge-reinforcement", "Kantenverstärkung & Widerspruchsregister", "contextra-graph (edge-reinforcement)", [
  ("278ca40ca", ["crates/memfuse-graph/src/synaptic.rs"], None),
  ("7bc666616", ["crates/memfuse-graph/src/synaptic.rs"], None),
  ("a8f95726a", ["crates/memfuse-graph/src/immune.rs", "crates/memfuse-graph/tests/csr_benchmark.rs"], None)]),
("07-adapt-pid-bandit", "PID, LinUCB, FC-TS, IPS Off-Policy, Replay", "contextra-adapt (neu, Ring 3)", [
  ("a6021318e", [C9+"adapt/src/bandit.rs", C9+"adapt/tests", C9+"router/src/router/dispatch_core.rs", C9+"router/src/router/outcomes.rs"], r"(bandit|dispatch_core|outcomes)"),
  ("1652ee33e", [C9+"router/src/arm_registry.rs", C9+"router/src/router/dispatch_core.rs", C9+"router/tests/fc_ts_routing_determinism.rs"], None),
  ("ba8a1832b", ["archiv/v0/crates/contextra-adapt"], None),
  ("6ad439d27", ["benchmarks/contextra-bench/src/replay.rs", "benchmarks/contextra-bench/REPLAY_PROTOCOL.md", "benchmarks/contextra-bench/tests/replay_test.rs"], None)]),
("08-scratchpad", "ClmScratchpad, StateGraph, session_dag", "contextra-engine (scratchpad)", [
  ("4efb4ced3", [C9+"agent/src/clm_scratchpad.rs"], None),
  ("33c14ae49", [C9+"agent/src/graph.rs"], None),
  ("ba8a1832b", ["archiv/v0/crates/contextra-graph/src/session_dag.rs"], None)]),
]
G += [("09-katc-rank-cognition","Kalibrierung/DiBuD/Transitivity (Archiv)","contextra-rank / contextra-engine",[("ba8a1832b",["archiv/v0/rank_archived","archiv/v0/crates/contextra-cognition"],None)]),
      ("10-katc-graph-vector","Perkolation/DiskANN/RaBitQ (Archiv)","contextra-graph / contextra-vector",[("ba8a1832b",["archiv/v0/vector_diskann","archiv/v0/crates/contextra-graph/src/percolation.rs"],None),
        ("9b033fec1",["acta/archive/_reserve/ann-backend/vector/src/quantize_rabitq.rs","acta/archive/_reserve/graph-ext/src/percolation.rs"],None)])]
# Kategorie C: letzter lebender Stand vor Löschung, dynamisch aufgelöst
KC = [("09-katc-rank-cognition", "Kalibrierung/Abstention/DiBuD, Transitivity Veto, Cognition", "contextra-rank (neu) / contextra-engine",
        [C9+"rank/src", C9+"cognition/src"]),
      ("10-katc-graph-vector", "Perkolation, DiskANN, RaBitQ", "contextra-graph / contextra-vector (1.2)",
        [C9+"graph/src/percolation.rs", C9+"vector/src/diskann", C9+"vector/src/diskann.rs", C9+"vector/src/quantize_rabitq.rs"])]
manifest, bad = [], collections.OrderedDict()
os.makedirs(Q, exist_ok=True); os.makedirs(P, exist_ok=True)
def put(gid, commit, label, f, rx):
    if rx and not re.search(rx, f): return
    data = git("show", f"{commit}:{f}")
    if not data: return
    dst = os.path.join(Q, gid, label, f); os.makedirs(os.path.dirname(dst), exist_ok=True)
    open(dst, "wb").write(data)
    txt = data.decode("utf8", "replace")
    head_has = bool(git("cat-file", "-e", f"HEAD:{f}")) or subprocess.run(["git","-C",R,"cat-file","-e",f"HEAD:{f}"],capture_output=True).returncode == 0
    manifest.append((gid, label, f, txt.count("\n"), hashlib.sha256(data).hexdigest()[:12], head_has))
    if f.endswith(".rs") and "/tests/" not in f and "/benches/" not in f:
        pats = {"unwrap/expect": r"\.unwrap\(\)|\.expect\(", "panic!/todo!/unreachable!": r"\bpanic!|\btodo!|\bunimplemented!|\bunreachable!",
                "HashMap/HashSet (D-185)": r"\bHash(Map|Set)\b", "Wanduhr (SystemTime/Instant::now)": r"SystemTime::now|Instant::now",
                "tokio in Ring 0": r"\btokio\b", "StorageEngine (Alt-API)": r"StorageEngine", "unsafe": r"\bunsafe\b",
                "serde_json::Value": r"serde_json::Value", "bio-Alt-Namen": r"(?i)synap|hebb|pheromon|immun|homeosta|thermostat|sleep_cycle|nucleat|stigmerg"}
        bad[(gid, label, f)] = {k: len(re.findall(v, txt)) for k, v in pats.items()}
for gid, title, tgt, entries in G:
    for commit, specs, rx in entries:
        for s in specs:
            for f in tree(commit, s): put(gid, commit, commit, f, rx)
        pf = [s for s in specs]
        patch = git("diff", f"{commit}^", commit, "--", *pf)
        if patch: open(os.path.join(P, f"{gid}__{commit}.patch"), "wb").write(patch)
for gid, title, tgt, specs in KC:
    for s in specs:
        la = last_alive(s)
        if not la: continue
        short = git("rev-parse", "--short", la).decode().strip()
        for f in tree(la, s): put(gid, short, short, f, None)
open(os.path.join(R,"restore","_scan.tmp"),"w").write(repr((manifest, list(bad.items()), [(g,t,tg) for g,t,tg,_ in G]+[(g,t,tg) for g,t,tg,_ in KC])))
print(len(manifest), "Dateien extrahiert")
