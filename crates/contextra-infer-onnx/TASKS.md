# TASKS.md — contextra-infer-onnx (Ring 2, **nicht** im Workspace)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §3/§4/§7.6/§8/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
- **Nicht** in `Cargo.toml` `members`/`capabilities.toml`.
- `[dependencies.ort]` nutzt `features = ["std", "download-binaries", "tls-rustls"]` ⇒ Build lädt Binärartefakte aus dem Netz (Supply-Chain-/Offline-Risiko, widerspricht reproduzierbarem CI); `default = []` ist bereits korrekt (`Cargo.toml:17`), Feature `onnx = ["dep:ort", …]`.
- Module: `config`, `embedder`, `reranker/`, `fakes`, `traits`.
- Befunde laut PLAN: `verify_path_safety` lässt externe absolute Pfade zu; Batch-`seq_len` nutzt `first` statt `max`.

## §2 Offene Arbeitspakete
- [ ] **`WP-01` (`F0.2`) — Workspace-Integration, `ort` `load-dynamic`**
  - **Spezifikation:** (1) `ort`: `download-binaries` entfernen, `load-dynamic` aktivieren (Laufzeit-Pfad über `ORT_DYLIB_PATH`/Config; fehlt die Lib ⇒ typisierter `Err(RuntimeUnavailable)`, **kein** Panic, **kein** Netzwerk-Download); (2) Aufnahme in `members`, `capabilities.toml`, SPEC §3.1/Anhang A (Regel 2); (3) `cargo deny check` (Lizenzen `ort`, `tokenizers`); (4) `ports-compat`: Implementierung von `Embedder`/`Reranker`-Ports.
  - **Gate:** `./scripts/verify.sh -p contextra-infer-onnx` ohne Netzwerk (`--offline`); `--features onnx` baut.
- [ ] **`WP-02` — `verify_path_safety` Härtung:** Modellpfade müssen nach `canonicalize` **innerhalb** des konfigurierten Modellverzeichnisses liegen (Symlink-Auflösung, `..`, absolute Fremdpfade ⇒ `Err(PathEscapes)`); Tests mit Symlink-Escape und `..`-Traversal.
- [ ] **`WP-03` — Batch-`seq_len`:** Padding auf `max(seq_len)` über den Batch (nicht `first`); Attention-Mask korrekt; Property-Test: Batch-Ergebnis je Element == Einzelaufruf (±1e-5).

## §3 Handoffs
- **Liefert an:** `contextra-mcp` (`WP-04`, Feature `onnx`), `contextra-bench` (Szenario B, Cross-Encoder).
