---
title: "WP-VEC-04 mmap-Sicherheit und Reader-Kapselung (FND-VEC-04)"
kind: wp
status: offen
id: WP-VEC-04
verified_at: null
spec_basis: d9ebd1192
source: Vector-Spez.
---

# WP-VEC-04 — mmap-Sicherheit und Reader-Kapselung (FND-VEC-04)

1. `MmapIndex`-Felder privat. Zugriff über `header()`, `node(i)`, `vector(i) -> &[u8]`, `connections(i, layer) -> ConnIter<'_>`.
2. `open_async` entfällt (Deprecated-Shim, der synchron delegiert und das in der Doku sagt). Ein echtes Async-Open gehört in einen Adapter-Crate, der Tokio kennt.
3. `OpenMode::{Mmap, ReadToHeap}`: `Mmap` ist schnell, `ReadToHeap` vermeidet SIGBUS-Risiko (Netzwerk-FS, Dritte, die schreiben). Dokumentierter Vertrag: Dateien sind nach Commit immutable; Writer ändern nie in place (gewährleistet WP-VEC-02).
4. Optionaler Shared-Advisory-Lock beim Mapping über `contextra-sys` (Feature `mmap`), da der Crate selbst `forbid(unsafe_code)` hat. Beim Fehlen des Locks Warnung, kein Abbruch.
5. `MmapIndex::open` ruft `sweep_stale_tmp` nicht selbst auf (Reader schreiben nie); das macht `HnswIndex::open` explizit.

**Akzeptanz:** Test, der die gemappte Datei per Rename ersetzt: Reader liest weiter konsistente Alt-Generation. Doku-Test für den Truncate-Vertrag.
