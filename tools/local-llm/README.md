# `tools/local-llm`: Suche über das eigene Repository

`contextra-dev` durchsucht Doku und Quellcode dieses Repositorys mit Contextra selbst (BM25, HNSW, RRF) und stellt die Suche als Stdio-MCP-Server bereit. Einziges Modell ist das kleine Embedding-Modell `nomic-embed-text` (rund 260 MiB). Es wird nur für eine Anfrage geladen und 30 s danach wieder entladen. Ist Ollama nicht erreichbar, sucht das Werkzeug mit BM25 allein und sagt das in der Antwort.

Generative Sprachmodelle nutzt das Werkzeug bewusst nicht: iGPU, Cargo und Browser teilen sich auf dem Entwicklungsrechner 10 GB RAM.

| Pfad | Zweck |
| --- | --- |
| `ctx-llm` | Aufruf-Wrapper; baut nur mit `build`, nie nebenbei |
| `contextra-dev/` | Eigenständiges Rust-Binary, nicht Teil des Workspace |
| `setup_models.sh` | Lädt das Embedding-Modell |
| `systemd/` | Dienstvorlagen für Ollama (Vulkan) |
| `thermal/`, `thermal_protect.sh` | TLP-Profil, Lüfter- und `ryzenadj`-Steuerung |

```bash
./tools/local-llm/setup_models.sh            # einmalig
./tools/local-llm/ctx-llm build              # einmalig, speicherbegrenzt über tools/cc/iso.sh
./tools/local-llm/ctx-llm index
./tools/local-llm/ctx-llm search "Lock-Rangordnung Store"
./tools/local-llm/ctx-llm status
./tools/local-llm/ctx-llm bench              # Embedding-Latenz und Retrieval-Qualität
```

MCP-Werkzeuge: `contextra_dev_search`, `contextra_dev_reindex`, `contextra_dev_status`. Der Server hält das Datenverzeichnis `target/local-llm/contextra-repo-db` exklusiv. Solange er läuft, kann kein zweiter Prozess denselben Index öffnen.

## Thermoschutz (einmalig mit `sudo` empfohlen)

Um den fehlerhaften ASUS-ACPI-Trip-Point (`critical = 103 °C`, `passive = 110 °C`) dauerhaft zu entschärfen und die APU 15–20 °C kühler laufen zu lassen:

```bash
sudo ./tools/local-llm/thermal_protect.sh install
sudo apt update && sudo apt install -y ryzenadj
sudo ./tools/local-llm/thermal_protect.sh llm-mode
```

Für reine CPU-Kompilierläufe kann jederzeit mit `sudo ./tools/local-llm/thermal_protect.sh turbo-mode` umgeschaltet werden.
