---
title: "Status: Architektur"
kind: status
status: informativ
---

# Status Architektur

Normtext: [crates.md](../spec/architecture/crates.md).

### 3.3 Abweichung `capabilities.toml` ↔ §3.1

`vector` erlaubt zusätzlich `crypto`; `db` erlaubt zusätzlich checkpoint, crypto, graph, rank, store, sys, text, vector (Ist: nur dev); `engine` zusätzlich crypto, sys; `bench` zusätzlich `sys` und es fehlt `rank` (WP-ARC-03); `durable-fs` erlaubt ports, sys, types (Ist: keine). `capabilities.toml` bekommt die Obergrenze aus §3.1.

---
