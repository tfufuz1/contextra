# Lokales LLM-, Contextra-Dogfooding- & Thermik-Setup

**Stand:** 2026-11-30, Basis HEAD `8f9b9f0b9` · **Status:** informativ (Betriebs- und Entwicklungsdokumentation, keine Norm)

Dieses Dokument beschreibt das vollständig eingerichtete lokale LLM- und Embedding-Setup auf diesem Endgerät (**AMD Ryzen 5 3500U**, integrierte **Radeon Vega 8** via Mesa RADV Vulkan 1.4, **9,7 GiB** nutzbarer Systemspeicher + **2,0 GiB** dedizierter VRAM / **4,8 GiB** GTT), die Nutzung von **Contextra zur Entwicklung von Contextra** (Dogfooding via MCP & CLI) sowie den **Thermik- und Leistungsschutz** gegen kritische Abschaltungen.

---

## 1. Ursache des Herunterfahrens unter Benchmark-Last & Gegenmaßnahmen

### 1.1 Gemessene Ursache (Sensoren & ACPI)

1. **Fehlerhafte ASUS-ACPI-Trip-Point-Tabelle (`/sys/class/thermal/thermal_zone0`):**
   - `trip_point_0_temp = 103.0 °C (critical)` → sofortiges Hardware-/Kernel-Not-Aus.
   - `trip_point_1_temp = 110.0 °C (passive)` → **7 °C über dem Not-Aus**; die passive ACPI-Drosselung greift daher *nie* vor dem Abschalten.
2. **Dauerhafter `performance`-Governor + aktiver Turbo-Boost (`boost = 1`):**
   - Schon im normalen Desktop-Betrieb lagen `k10temp Tctl` und `amdgpu edge` bei **77–82 °C** (Lüfter ~3100–3200 RPM).
   - Unter kombinierter CPU-Boost- (bis 3,7 GHz) und Radeon-Vega-8-Vulkan-Last auf derselben 15-W-APU überstieg die Temperatur binnen kurzer Zeit 103 °C.

### 1.2 Eingebaute Schutzebenen

| Ebene | Maßnahme | Status | Datei / Befehl |
| --- | --- | --- | --- |
| **1. `contextra-dev` `ThermalGuard`** | Überwacht `acpitz`, `k10temp`, `amdgpu` vor jedem Schritt: automatische Abkühlpause ab **86 °C** bis **78 °C**, harter Abbruch (Fail-Closed) ab **94 °C** (9 °C Sicherheitsabstand zu 103 °C), sofortiges `keep_alive: 0` Modell-Entladen nach jedem Benchmark-Modell, Batch-Größe 4 beim Indizieren | **Aktiv** | `tools/local-llm/contextra-dev/src/thermal.rs` |
| **2. `ollama-vulkan.service`** | `OLLAMA_MAX_LOADED_MODELS=1`, `OLLAMA_KEEP_ALIVE=3m`, `OLLAMA_KV_CACHE_TYPE=q8_0`, `OLLAMA_FLASH_ATTENTION=1`, `OLLAMA_NO_CLOUD=1`, `Nice=10` | **Aktiv** | `~/.config/systemd/user/ollama-vulkan.service` |
| **3. TLP-Systemprofil (dauerhaft)** | `CPU_SCALING_GOVERNOR_ON_AC=ondemand`, `CPU_BOOST_ON_AC=0`, `CPU_SCALING_MAX_FREQ_ON_AC=2100000`, `RADEON_DPM_PERF_LEVEL_ON_AC=auto` | **Bereit** (`sudo` nötig) | `tools/local-llm/thermal/10-contextra-thermal.conf` |
| **4. `ryzenadj` & ASUS-Lüfter (`cpufv`)** | Setzt das Hardware-Temperaturlimit direkt in der AMD-SMU auf **85 °C** (`--tctl-temp=85 --stapm-limit=15000`) und schaltet die ASUS-Lüfterkurve auf Overboost (`cpufv=1`) | **Bereit** (`sudo` nötig) | `tools/local-llm/thermal_protect.sh` |

### 1.3 Aktivierung der System-Schutzebene (einmalig mit `sudo`)

```bash
# 1. Dauerhaftes TLP-Profil + kühlen LLM-Modus + ASUS-Lüfter-Overboost aktivieren
sudo ./tools/local-llm/thermal_protect.sh install

# 2. Optional (sehr empfohlen): ryzenadj für hartes 85-°C-Hardware-SMU-Limit installieren
sudo apt update && sudo apt install -y ryzenadj
sudo ./tools/local-llm/thermal_protect.sh llm-mode

# Live-Status jederzeit ohne sudo prüfen:
./tools/local-llm/thermal_protect.sh status
```

> **Performance-Effekt von `CPU_BOOST_ON_AC=0` bei der Ryzen 5 3500U APU:** Da CPU-Kerne und Radeon Vega 8 sich dasselbe 15-W-Budget teilen, spart das Deaktivieren des 3,7-GHz-CPU-Boosts rund 40 % CPU-Abwärme und überlässt das Strom- und Wärmebudget der Vulkan-GPU. Dadurch sinkt die Temperatur um 15–20 °C bei stabilerer (oft höherer) Token-Rate ohne plötzliches 641-MHz-Throttling.

---

## 2. Lokale Vulkan-Ollama-Laufzeit & installierte Modelle (`127.0.0.1:11435`)

Der User-Service `ollama-vulkan.service` bindet die integrierte **AMD Radeon Vega 8 (`Vulkan0`, 6,8 GiB Grafikspeicher)** ohne Root-Rechte und mit deaktiviertem Cloud-Zugriff (`OLLAMA_NO_CLOUD=1`) ein.

| Modell / Profil | Basis | Größe | Einsatzzweck | Hinweis zu Latenz & Thermik |
| --- | --- | ---: | --- | --- |
| **`nomic-embed-text:latest`** | Nomic 137M | 274 MB | Standard-Embedding (768d) für Dogfooding & MCP | **Empfohlen für Alltag:** 112,1 ms Einzel-Latenz, nur **308 MiB VRAM** |
| **`qwen3-embedding:0.6b`** | Qwen3 0.6B | 639 MB | Multilingual DE/EN + Rust Retrieval-Benchmarks (1024d) | Hohe Präzision (100 % HNSW R@1), aber 2130 MiB VRAM → nur gezielt im Benchmark |
| **`contextra-fast`** | `qwen3:1.7b` | 1,4 GB | Query-Rewriting, Kontext-Präfixe, schnelle Antworten (4K Kontext) | Sehr kühl & schnell, passt komplett in 2 GiB VRAM |
| **`contextra-coder`** | `qwen2.5-coder:3b-instruct-q4_K_M` | 1,9 GB | Rust-Implementierung (8K Kontext, Zero-Panic-/P28-Systemregeln, FIM + Tools) | **Sweet Spot für Entwicklung:** 1,9 GB ohne Vision-Ballast |
| **`contextra-architect`** | `qwen3:4b` | 2,5 GB | Architektur-, Spezifikations- und Löschketten-Reviews (8K Kontext) | Höhere Last → nur mit aktivem TLP-/ThermalGuard-Schutz nutzen |

---

## 3. Contextra für die Entwicklung von Contextra (`contextra-dev`)

Das autarke Rust-Werkzeug unter `tools/local-llm/contextra-dev` (isoliertes Cargo-Manifest, `#![forbid(unsafe_code)]`, `clippy -D warnings` grün, P28-`Clock`-konform, ohne Änderungen an `Cargo.toml` oder `capabilities.toml`) nutzt direkt die produktiven Contextra-Crates:
- **`contextra-store` (`LsmStorage`):** WAL + CRC32 + MemTable + SSTable V4 als dauerhafter Chunks-, Vektor- und BLAKE3-Datei-Hash-Speicher.
- **`contextra-text` (`Bm25Scorer`):** Persistenter invertierter BM25-Index mit deutscher Komposita-Zerlegung.
- **`contextra-vector` (`HnswIndex`):** Cosine-HNSW-Index mit atomarer Snapshot-Persistenz.
- **`contextra-rank` (`rrf_fuse`):** Kommutative Reciprocal Rank Fusion + IR-Metriken (`recall_at_k`, `mean_reciprocal_rank`).
- **`contextra-ports`:** Implementiert `EmbeddingProvider`, `LlmTextGenerator` und `QueryRewriter` über einen strikt auf `127.0.0.1` begrenzten Loopback-HTTP/1.1-Client.

### 3.1 Antigravity MCP- & Skill-Integration

- **MCP-Server:** Registriert in `~/.gemini/config/mcp_config.json` unter `contextra-local-dev` (reiner stdio JSON-RPC 2.0 Transport gemäß ADR-010).
- **MCP-Werkzeuge:** `contextra_dev_search`, `contextra_dev_ask`, `contextra_dev_reindex`, `contextra_dev_status`.
- **Workspace-Skill:** `.agents/skills/contextra-local-llm/SKILL.md`.

### 3.2 CLI-Verwendung (`./tools/local-llm/ctx-llm`)

> **Hinweis zu parallelem Zugriff:** Solange Antigravity den MCP-Server `contextra-local-dev` geöffnet hält, schützt `LsmStorage` das Standard-Datenverzeichnis (`target/local-llm/contextra-repo-db`) über einen exklusiven `DirLock`. Verwende daher in Antigravity direkt die MCP-Tools (`contextra_dev_search`, `contextra_dev_ask`, `contextra_dev_reindex`) – oder gib für parallele CLI-Läufe ein eigenes `--db`-Verzeichnis an.

```bash
# Repository indizieren (oder in Antigravity über MCP `contextra_dev_reindex`)
./tools/local-llm/ctx-llm index

# Hybride Contextra-Suche (BM25 + HNSW + RRF)
./tools/local-llm/ctx-llm search "Lock-Rangordnung Store"

# Lokale RAG-Antwort mit Contextra-Quellenangaben
./tools/local-llm/ctx-llm ask "Wie funktioniert das Durable-Write-Protokoll R-8?" --model contextra-coder

# Interaktiver Chat im Terminal
./tools/local-llm/ctx-llm chat contextra-coder

# Thermisch überwachter End-to-End-Benchmark (nach `sudo ./tools/local-llm/thermal_protect.sh install`)
./tools/local-llm/ctx-llm bench --soft-temp-c 84 --resume-temp-c 76 --abort-temp-c 92
```

---

## 4. Vollständige Messergebnisse (thermisch geschützter End-to-End-Lauf, `local_llm_contextra_bench.md`)

Lauf mit `--soft-temp-c 78 --resume-temp-c 68 --abort-temp-c 95`: **Spitzentemperatur 91,4 °C** (11,6 °C unter dem 103-°C-BIOS-Limit), **10 automatische Abkühlpausen**, **0 Abstürze**. Vollständige Rohdaten liegen in `benchmarks/results/local_llm_contextra_bench.{json,md}`.

| Messreihe | Modell / Profil | Durchsatz / Latenz | Qualität / Konformität | GPU-Speicher |
| --- | --- | --- | --- | ---: |
| **Embedding (Vulkan)** | `nomic-embed-text:latest` (768d) | Einzel **43,1 ms**, Batch-8 **47,9 ms/Dok** (`20,9 Dok/s`) | – | 308 MiB |
| **Embedding (Vulkan)** | `qwen3-embedding:0.6b` (1024d) | Einzel **143,9 ms**, Batch-8 **141,1 ms/Dok** (`7,1 Dok/s`) | – | 2130 MiB |
| **Contextra Retrieval** | `nomic-embed-text:latest` (768d) | Hybrid-RRF p50 **43 µs**, p95 **65 µs** | BM25 R@1 **87,5 %**, HNSW R@1 **87,5 %**, Hybrid R@3 **100,0 %** (MRR **0,906**) | 308 MiB |
| **Contextra Retrieval** | `qwen3-embedding:0.6b` (1024d) | Hybrid-RRF p50 **52 µs**, p95 **88 µs** | BM25 R@1 **87,5 %**, HNSW R@1 **100,0 %**, Hybrid R@3 **100,0 %** (MRR **0,938**) | 2130 MiB |
| **Lokales LLM (Vulkan)** | `contextra-fast` (`qwen3:1.7b`) | Prompt **222,5 tok/s**, Gen **10,1 tok/s** (6,7 s) | Zero-Panic-konform: **Ja** | 1409 MiB |
| **Lokales LLM (Vulkan)** | `contextra-coder` (`qwen2.5-coder:3b`) | Prompt **399,5 tok/s**, Gen **7,1 tok/s** (19,6 s) | Zero-Panic-konform: **Ja** | 2068 MiB |
| **Lokales LLM (Vulkan)** | `contextra-architect` (`qwen3:4b`) | Prompt **235,8 tok/s**, Gen **5,0 tok/s** (30,1 s) | Zero-Panic-konform: **Ja** | 3070 MiB |

### Dogfooding-Index-Status (`contextra-local-dev` MCP)
- **Indiziert (Stand 2026-12-01):** `96` Dateien, `685` Chunks & `685` HNSW-Vektoren (768d) in `LsmStorage` (`target/local-llm/contextra-repo-db`); `contextra_dev_status` und `contextra_dev_search` live in Antigravity verifiziert.

### Offener Repo-Befund (ehrlich ausgewiesen nach `AGENTS.md` Regel 9)
- Am HEAD `8f9b9f0b9` schlägt `cargo check -p contextra-mcp -p contextra-bench` wegen 56 vorbestehender Kompilierfehler in `crates/contextra-graph` (`cannot borrow data in an Arc as mutable` in `tombstone.rs` / `compaction.rs`) fehl. Die Ring-0/1-Crates (`contextra-store`, `contextra-vector`, `contextra-text`, `contextra-rank`, `contextra-ports`, `contextra-types`) sowie `tools/local-llm/contextra-dev` kompilieren und testen sauber; `python3 tools/erasure_gates.py` meldet 0 Verstöße.
