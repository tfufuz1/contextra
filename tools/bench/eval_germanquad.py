#!/usr/bin/env python3
"""E6: deutsche Suchqualität auf GermanQuAD (deepset, CC BY 4.0).

Lädt zwei Parquet-Dateien mit fester Revision und Prüfsumme nach target/eval/ (nie einchecken),
bildet Korpus und Fragen, holt Einbettungen von einem lokalen Ollama und wertet mit
`eval-de` (benchmarks/contextra-bench) drei Varianten aus. Ohne Ollama oder mit
`--modell keins` wird nur die Wortsuche gemessen.

Voraussetzungen: `duckdb` (CLI) und ein gebautes `eval-de`:
    tools/cc/iso.sh cargo build --release --locked -p contextra-bench --bin eval-de

Korpus: alle 474 Test-Absätze, mit --ablenker zusätzlich Trainings-Absätze. Fundstelle je Frage ist
genau der Absatz, zu dem sie gestellt wurde. Fragen und Ablenker werden nach SHA-256
ausgewählt, der Lauf ist damit reproduzierbar.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import sys
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REVISION = "a2f3a59f0be843fc305d0417d7292ef0b1a66884"
BASE = f"https://huggingface.co/datasets/deepset/germanquad/resolve/{REVISION}/plain_text"
SHA256 = {
    "test": "c154513e016e73e4e32b46b48010f24a435ad7b0e96cc3858cfc20c7d29649bc",
    "train": "319334092605ed9ade8a1e6535584debb2e99def474697417a06ad4a455bf0ec",
}
# Aufgabenpräfixe laut Modellkarten.
PREFIXES = {
    "nomic-embed-text": ("search_document: ", "search_query: "),
    "qwen3-embedding:0.6b": (
        "",
        "Instruct: Given a web search query, retrieve relevant passages that answer the query\nQuery:",
    ),
}


def stable_key(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def fetch(split: str, raw: Path) -> Path:
    path = raw / f"{split}.parquet"
    if not path.is_file():
        raw.mkdir(parents=True, exist_ok=True)
        with urllib.request.urlopen(f"{BASE}/{split}/0000.parquet", timeout=300) as resp:
            path.write_bytes(resp.read())
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    if digest != SHA256[split]:
        raise SystemExit(f"Prüfsumme von {path} weicht ab: {digest}")
    return path


def rows(path: Path, columns: str) -> list[dict]:
    query = f"SELECT {columns} FROM read_parquet('{path.name}')"
    out = subprocess.run(
        ["duckdb", "-json", "-c", query], cwd=path.parent, check=True, capture_output=True, text=True
    )
    return json.loads(out.stdout)


def build_dataset(test: list[dict], train: list[dict], questions: int, distractors: int):
    """Liefert (docs, fragen); `docs` sind eindeutige Absätze."""
    test_ctx = {r["context"] for r in test}
    extra = sorted({r["context"] for r in train} - test_ctx, key=stable_key)[:distractors]
    docs = [{"id": f"p{stable_key(c)[:16]}", "text": c} for c in sorted(test_ctx, key=stable_key) + extra]
    picked = sorted(test, key=lambda r: stable_key(f"{r['id']}|{r['question']}"))[:questions]
    qs = [{"text": r["question"], "expected": f"p{stable_key(r['context'])[:16]}"} for r in picked]
    return docs, qs


def ollama(url: str, path: str, body: dict) -> dict:
    req = urllib.request.Request(
        url + path, data=json.dumps(body).encode(), headers={"Content-Type": "application/json"}
    )
    with urllib.request.urlopen(req, timeout=900) as resp:
        return json.load(resp)


def embed(url: str, model: str, texts: list[str], threads: int, cache: Path, batch: int = 8) -> list[list[float]]:
    """Bettet `texts` ein. Jedes Ergebnis landet sofort in `cache`: Abbrüche setzen fort."""
    known: dict[str, list[float]] = {}
    if cache.is_file():
        for line in cache.read_text(encoding="utf-8").splitlines():
            try:
                entry = json.loads(line)
                known[entry["key"]] = entry["vector"]
            except (ValueError, KeyError):
                continue  # beim Abbruch halb geschriebene Zeile
    missing = [t for t in texts if stable_key(t) not in known]
    with cache.open("a", encoding="utf-8") as fh:
        for i in range(0, len(missing), batch):
            part = missing[i : i + batch]
            reply = ollama(
                url,
                "/api/embed",
                {"model": model, "input": part, "truncate": True, "options": {"num_thread": threads}},
            )
            if len(reply["embeddings"]) != len(part):
                raise SystemExit("Ollama lieferte zu wenige Einbettungen")
            for text, vector in zip(part, reply["embeddings"]):
                known[stable_key(text)] = vector
                fh.write(json.dumps({"key": stable_key(text), "vector": vector}) + "\n")
            fh.flush()
            print(f"  eingebettet: {i + len(part)}/{len(missing)}", file=sys.stderr, flush=True)
    return [known[stable_key(t)] for t in texts]


def write_jsonl(path: Path, items: list[dict]) -> None:
    path.write_text("".join(json.dumps(x, ensure_ascii=False) + "\n" for x in items), encoding="utf-8")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--modell", default="nomic-embed-text", help="Ollama-Modell oder 'keins'")
    ap.add_argument("--ollama", default="http://127.0.0.1:11434")
    ap.add_argument("--fragen", type=int, default=200)
    ap.add_argument("--ablenker", type=int, default=0)
    ap.add_argument("--threads", type=int, default=3, help="CPU-Threads des Embedding-Modells (Überbuchung bremst llama.cpp stark)")
    ap.add_argument("--binary", default=str(ROOT / "target/release/eval-de"))
    args = ap.parse_args()

    base = ROOT / "target/eval/germanquad"
    test = rows(fetch("test", base / "raw"), "id, context, question")
    train = rows(fetch("train", base / "raw"), "context")
    docs, questions = build_dataset(test, train, args.fragen, args.ablenker)

    data = base / args.modell.replace(":", "_").replace("/", "_")
    data.mkdir(parents=True, exist_ok=True)
    cached = data / "corpus.jsonl"
    meta = {"modell": args.modell, "fragen": len(questions), "dokumente": len(docs), "revision": REVISION}
    meta_path = data / "meta.json"
    fresh = not (cached.is_file() and meta_path.is_file() and json.loads(meta_path.read_text()) == meta)
    if fresh:
        if args.modell != "keins":
            doc_prefix, query_prefix = PREFIXES.get(args.modell, ("", ""))
            try:
                for items, prefix in ((docs, doc_prefix), (questions, query_prefix)):
                    for item, vec in zip(items, embed(args.ollama, args.modell, [prefix + x["text"] for x in items], args.threads, data / "embeddings.jsonl")):
                        item["vector"] = vec
                ollama(args.ollama, "/api/embed", {"model": args.modell, "input": [], "keep_alive": 0})
            except (urllib.error.URLError, OSError) as exc:
                print(f"Ollama nicht erreichbar ({exc}); Bedeutungssuche bleibt ungeprüft, nutze --modell keins",
                      file=sys.stderr)
                return 1
        write_jsonl(cached, docs)
        write_jsonl(data / "questions.jsonl", questions)
        meta_path.write_text(json.dumps(meta), encoding="utf-8")

    print(f"Datensatz: {json.dumps(meta, ensure_ascii=False)}")
    return subprocess.run([args.binary, str(data), str(data / "bericht.json")], check=False).returncode


if __name__ == "__main__":
    sys.exit(main())
