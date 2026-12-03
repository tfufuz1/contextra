# TASKS.md — contextra-sys (Ring 0 / unsafe-Insel)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| `vault.rs`/`mlock.rs` (`D-30`) | **ERLEDIGT** (nicht mehr in `src/`) | `ls src/` |
| `DirLock`, `write_atomic`, `sync_dir`, `PlatformCaps` | **FEHLEN** in `contextra-sys`; `DirLock` existiert nur dupliziert in `contextra-store/src/util.rs:81` (löscht Lock-File beim Drop ⇒ Race; Fehler als `Storage("Datenverzeichnis bereits in Benutzung")`) | `rg DirLock crates` |
| `D-07` `sync_dir`-Fehler verschluckt | **OFFEN** (laut Inventar `persistence/atomic.rs:40` `let _ = dir.sync_all()`; Datei am HEAD per `rg "let _ = .*sync_all" crates` neu lokalisieren — Treffer in `store` = 0, ggf. in `engine`/`checkpoint`) | – |
| `D-09` Miri | **OFFEN:** `durability::tests::test_durable_flush_dir` (`src/durability.rs:345`) ⇒ `unsupported operation: fsync is only supported on file-backed file descriptors`; blockiert alle Folgetests unter `miri__sys__{sb,tb}` | `logs/116,117` |
| ASan | **PASS** (29) | – |
| `unsafe`-Inventar | 18 Stellen; jede braucht `// SAFETY:` | `logs/036` |

## §2 Offene Arbeitspakete

- [ ] **`WP-02` (`F1.3`) — Durability-Primitiven, `DirLock`, Miri-Isolation**
  - **Stand 2026-12-03:** nur Punkt 1 (`DirLock`, `src/dirlock.rs`, ohne SIGKILL-Test). Offen: 2–6.
  - **Findings:** `D-07`, `D-09` · **Depends on:** `contextra-types` `WP-03` (`DirSyncUnavailable`, Lock-Fehler) · **Scope:** `src/{durability,posix,acl_win32,error,lib}.rs`, `tests/`
  - **Spezifikation:**
    1. **`DirLock`**: `File::try_lock()` (std ≥ 1.89, fallback `flock`/`LockFileEx` im `unsafe`-Insel-Code mit `// SAFETY:`) auf **dauerhaft belassener** Datei `.dirlock` im Datenverzeichnis; **kein** Unlink beim Drop (Race: A löscht Datei, B hält Lock auf altem Inode, C lockt neuen). Fehler `AlreadyLocked{path}` typisiert (nicht `String`). Test: 2 Prozesse/Threads, zweiter erhält `AlreadyLocked`; Lock wird bei Prozess-Kill (SIGKILL-Test via `contextra-testkit`) freigegeben.
    2. **`write_atomic(path, bytes)`**: Temp-Datei `.{ziel}.{pid}.{zähler}.tmp` im selben Verzeichnis → `write_all_durable` → `sync_all` → `rename` → `sync_dir(parent)`; **jeder** Fehler propagiert (kein `let _ =`). Temp-Cleanup bei Fehler (best effort, Fehler nur geloggt).
    3. **`sync_dir`**: Unix `File::open(dir).sync_all()`; Windows ⇒ `Err(DirSyncUnavailable)` (explizit statt stillem `Ok(())` wie `durability.rs:176-180`), Aufrufer entscheiden per `PlatformCaps`.
    4. **`PlatformCaps`** (`dir_fsync: bool`, `mmap: bool`, `hardlink: bool`) einmalig ermittelt.
    5. **Miri (`D-09`):** `test_durable_flush_dir` mit `#[cfg_attr(miri, ignore = "requires OS fsync")]`; restliche Tests unter `miri__sys__{sb,tb}` grün. Keine Logik-`cfg(miri)`-Verzweigungen im Produktionscode.
    6. Crash-/Fault-Test (Regel 4): `fault-injection`-Feature (`set_fail_fsync`) ⇒ `write_atomic` hinterlässt nie ein halbes Ziel.
  - **Gate:** `./scripts/verify.sh -p contextra-sys`; `miri__sys__{sb,tb}`, `san__asan__sys` PASS.

- [ ] **`WP-03` (`F1.3`/`F4.1`) — `sys_bench`, Doku, Miri-Smoke** · **Spezifikation:** `sys_bench` ohne Panic bei `StorageFull`/`MemoryLockFailed` (typisierter Skip mit `INVALID`-Vermerk statt Abbruch); `E-DOC-05` nachziehen. **Gate:** `cargo bench -p contextra-sys --no-run`.

- [ ] **`WP-04` (`D-42`, `E-43`) — `SealedMap::advise` + `AsRef<[u8]>` für Zero-Copy-SSTable-Reads**
  - **Spezifikation:** [`PLAN.md`](PLAN.md) `WP-04`. **Liefert an:** `store` `WP-P2`.
  - **Gate:** Miri (`cfg(miri)`-Fallback) + ASan grün; Unlink-während-Mapping-Test.

## §3 Handoffs
- **Liefert an:** `contextra-store` (`WP-L1`: `DirLock`), `contextra-checkpoint`/`engine` (`write_atomic`, `sync_dir`), `contextra-ports` (`Vfs::sync_dir`-Vertrag).
