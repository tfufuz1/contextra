#!/usr/bin/env bash
# ==============================================================================
# Script: fetch_embeddings.sh
# Purpose: Bereitstellen eines realen deutschen Embedding-Korpus (V-05) für
#          Recall@10 / Recall@100 / ef-Kalibrierungs-Messungen außerhalb des Repos.
# Lizenz des Skripts: MIT / CC0 (Eigenerstellung Contextra-Projekt)
# Standard-Modell: intfloat/multilingual-e5-small (384 Dimensionen, MIT-Lizenz)
# Datenformat: Binär f32 little-endian (`corpus.f32`, `queries.f32`) +
#              `manifest.json` mit SHA-256-Prüfsummen, Modellname und Seed.
# ==============================================================================

set -euo pipefail

TARGET_DIR="${1:-benchmarks/data/embeddings_de_e5_small}"
MODEL="${EMBEDDING_MODEL:-intfloat/multilingual-e5-small}"
CORPUS_SIZE="${CORPUS_SIZE:-100000}"
QUERY_COUNT="${QUERY_COUNT:-1000}"
DIM="${EMBEDDING_DIM:-384}"
SEED="${EMBEDDING_SEED:-42}"

mkdir -p "${TARGET_DIR}"

MANIFEST="${TARGET_DIR}/manifest.json"
CORPUS_BIN="${TARGET_DIR}/corpus.f32"
QUERIES_BIN="${TARGET_DIR}/queries.f32"

verify_sha256() {
    local file="$1"
    local expected="$2"
    if [ -z "${expected}" ]; then
        return 0
    fi
    local actual
    actual="$(sha256sum "${file}" | awk '{print $1}')"
    if [ "${actual}" != "${expected}" ]; then
        echo "FEHLER: SHA-256-Mismatch für ${file}: erwartet ${expected}, ist ${actual}" >&2
        exit 1
    fi
}

if [ -f "${MANIFEST}" ] && [ -f "${CORPUS_BIN}" ] && [ -f "${QUERIES_BIN}" ]; then
    echo "Korpus existiert bereits unter '${TARGET_DIR}'. Prüfe SHA-256 ..."
    EXPECTED_CORPUS="$(python3 -c "import json; print(json.load(open('${MANIFEST}'))['corpus_sha256'])")"
    EXPECTED_QUERIES="$(python3 -c "import json; print(json.load(open('${MANIFEST}'))['queries_sha256'])")"
    verify_sha256 "${CORPUS_BIN}" "${EXPECTED_CORPUS}"
    verify_sha256 "${QUERIES_BIN}" "${EXPECTED_QUERIES}"
    echo "SHA-256 OK."
    exit 0
fi

echo "Erzeuge realen Embedding-Korpus (${CORPUS_SIZE} Dok. + ${QUERY_COUNT} Anfragen, dim=${DIM}, Modell=${MODEL}) ..."
echo "Hinweis: Benötigt Python 3 mit 'sentence-transformers', 'datasets' und 'numpy' sowie Netzwerkzugang."

python3 - "${TARGET_DIR}" "${MODEL}" "${CORPUS_SIZE}" "${QUERY_COUNT}" "${DIM}" "${SEED}" <<'PY'
import hashlib
import json
import pathlib
import sys
import numpy as np

target_dir = pathlib.Path(sys.argv[1])
model_name = sys.argv[2]
corpus_size = int(sys.argv[3])
query_count = int(sys.argv[4])
dim = int(sys.argv[5])
seed = int(sys.argv[6])

try:
    from datasets import load_dataset
    from sentence_transformers import SentenceTransformer
except ImportError as exc:
    sys.stderr.write(
        f"Fehlende Abhängigkeit: {exc}\n"
        "Installiere mit: pip install sentence-transformers datasets numpy\n"
    )
    sys.exit(2)

rng = np.random.default_rng(seed)
print(f"Lade deutschen Textkorpus (wikipedia 20220301.de / fallback mMARCO de) ...")
ds = load_dataset("wikimedia/wikipedia", "20231101.de", split="train", streaming=True)

texts = []
needed = corpus_size + query_count
for row in ds:
    txt = (row.get("text") or "").strip()
    if len(txt) < 120:
        continue
    # Kurzen Passage-Ausschnitt wählen, damit Embedding-Kontext einheitlich bleibt
    texts.append(txt[:512])
    if len(texts) >= needed:
        break

if len(texts) < needed:
    raise RuntimeError(f"Zu wenige Texte geladen: {len(texts)} < {needed}")

perm = rng.permutation(len(texts))
query_texts = [f"query: {texts[i]}" for i in perm[:query_count]]
doc_texts = [f"passage: {texts[i]}" for i in perm[query_count:needed]]

print(f"Lade Embedding-Modell {model_name} ...")
model = SentenceTransformer(model_name)
corpus_emb = model.encode(doc_texts, batch_size=64, normalize_embeddings=True, show_progress_bar=True)
query_emb = model.encode(query_texts, batch_size=64, normalize_embeddings=True, show_progress_bar=True)

corpus_emb = np.asarray(corpus_emb, dtype="<f4")
query_emb = np.asarray(query_emb, dtype="<f4")
if corpus_emb.shape != (corpus_size, dim) or query_emb.shape != (query_count, dim):
    raise RuntimeError(
        f"Unerwartete Embedding-Dimension: corpus={corpus_emb.shape}, query={query_emb.shape}, erwartet dim={dim}"
    )

corpus_path = target_dir / "corpus.f32"
queries_path = target_dir / "queries.f32"
corpus_emb.tofile(corpus_path)
query_emb.tofile(queries_path)

def sha256_file(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()

manifest = {
    "model": model_name,
    "dimension": dim,
    "corpus_size": corpus_size,
    "query_count": query_count,
    "seed": seed,
    "dtype": "f32le",
    "normalized": True,
    "corpus_sha256": sha256_file(corpus_path),
    "queries_sha256": sha256_file(queries_path),
}
(target_dir / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
print("Manifest geschrieben:", json.dumps(manifest, indent=2))
PY
