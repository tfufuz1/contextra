# D-204 — Korrigierte Adaptive Regelung, Thread-Topologie, P0-Coalescing und gehärtete C-ABI

**Status:** Angenommen, 2026-12-16 · **Ergänzt:** `D-186`, `D-187`, `D-190`, `D-198`, `D-199` · **SPEC:** §3, §4, §8, §9

## Kontext
Im Audit der Robotik-Spezifikation wurden vier gravierende Korrektheits- und Stabilitätsfehler in Concurrency, FFI und adaptiver Steuerung identifiziert:
1. Die Kombination aus `INV-ROB-2` (begrenzt, blockierungsfrei) und `INV-ROB-9` (P0 nie verwerfen) verletzt das Schubfachprinzip bei P0-Fluten oberhalb der Flash-`fsync`-Rate.
2. Rust ≥ 1.81 abortiert bei unaufgefangenem Panic an `extern "C"` deterministisch (`SIGABRT`); zudem fehlten `catch_unwind`, `struct_size`, `ctx_str`-Slices und `ctx_emergency_wipe`, und `ctx_observe` hatte ein blockierendes `deadline_ms`.
3. Der spezifizierte PID-Regler hatte durch `(50 − 200) = −150` positives Feedback und einen Doppel-Integrator; der Lyapunov-Wächter kollabierte als Teleskopsumme auf `0` bei Stufendrift und `NaN` bei `d = 0`; Sherman-Morrison in LinUCB driftet im Langzeitbetrieb numerisch und friert die Exploration ein.
4. Synchrone ROS-2-Services für `erase_subject` und `export` blockieren Executor-Threads.

## Entscheidung
1. **Auflösung `INV-ROB-2` vs. `INV-ROB-9` (P0-Coalescing):**
   - Die reservierte P0-Hälfte (`P0_QUEUE_RATIO = 0.5`) der Beobachtungs-Warteschlange koalesziert identische P0-Ereignisse je `(source_id, event_code)` deterministisch (`repeat_count += 1`, `last_seen_ns`).
   - Läuft die P0-Hälfte durch *distinkte* P0-Ereignisse voll, blockiert `try_observe`/`ctx_try_observe` niemals (`INV-ROB-2` hat absoluten Vorrang), sondern liefert sofort `CTX_ERR_P0_OVERFLOW`, inkrementiert `p0_dropped_total` und feuert einen lock-freien Diagnose-Alarm.
2. **Normative Viersäulen-Thread-Topologie (`D-198`):**
   - **Säule 1 (Steuerebenen-Ingest):** Lock-freie MPSC-Ringpuffer-Einreihung ohne Tokio-Betretung und ohne blockierenden Mutex (`p99,9 ≤ 100 µs`).
   - **Säule 2 (Interne Tokio-I/O-Runtime):** Im Handle gekapselt (`1 / 2 / 4` Worker in Micro / Edge / Standard+Regulated) ausschließlich für Leerungs-Task, Fristen und (nur im alten Kern) Writer-Aktor, Flush und Compaction sowie lokale HTTP-Embedder.
   - **Säule 3 (Getrennter `ComputePool`):** Dedizierter Thread-Pool mit getrennten Semaphoren (`L1_PERMITS` vs. `L2_PERMITS`), angebunden per `tokio::sync::oneshot`. Kein Tokio-Worker führt CPU-Suche aus; kein Compute-Thread ruft `block_on` auf.
   - **Säule 4 (Kooperatives `DeadlineGuard`-Token):** Alle CPU-Suchschleifen (Text, Vektor, Relationen/Graph) prüfen alle `DEADLINE_CHECK_STRIDE = 64` [P] Knoten/Blöcke gegen `CLOCK_BOOTTIME` und liefern bei Ablauf Anytime-Teilergebnisse mit `deadline_hit = true`.
3. **Gehärtete C-ABI (`contextra-ffi`, Ring 4, Release 1.1) & ROS-2-Brücke:**
   - `contextra-ffi` DARF ausschließlich mit `panic = "unwind"` (`[profile.release]` oder dediziertes `[profile.release-ffi]` mit `lto = "fat"`, `panic = "unwind"` — **niemals** `release-dist` oder `release-abort`) gebaut werden; ein `#[cfg(panic = "abort")] compile_error!(...)`-Gate in `contextra-ffi` erzwingt dies fail-closed zur Compilezeit. Jede `extern "C"`-Funktion wrappt in `std::panic::catch_unwind`, markiert den Handle im Fehlerfall als `Poisoned` und liefert `CTX_ERR_PANIC`.
   - Alle Eingabe-Structs tragen `uint32_t struct_size`, alle Strings sind `ctx_str { const uint8_t* ptr; size_t len; }`, `ctx_try_observe` hat kein `deadline_ms`, `ctx_emergency_wipe` ist Pflichtbestandteil, `contextra_abi_version()` kodiert SemVer `(major << 22) | (minor << 12) | patch`.
   - In der externen ROS-2-Brücke sind `/contextra/erase_subject` und `/contextra/export` zwingend **ROS-2-Actions (`rclcpp_action`)** mit Progress-Feedback und Cancel-Token; der Node nutzt `MultiThreadedExecutor` mit getrennten `CallbackGroups` und berücksichtigt `rmw_zenoh_cpp`-SHM-Puffer (48 MiB Default) im System-RAM-Budget.
4. **Korrigierte Mathematik für `contextra-adapt` (Ring 3, Release 1.2, Schattenmodus Pflicht `INV-ROB-8`, ≤ 2 % CPU):**
   - **Velocity-PI-Latenzregler (ersetzt defekten PID):** `Δu_t = k_p (e_t - e_{t-1}) + k_i · e_t · Δt`, `pool_t = clamp(pool_{t-1} + round(Δu_t · (pool_max - pool_min)), pool_min, pool_max)` mit `k_p ∈ [0,25; 0,40]`, `k_i ∈ [0,30; 0,35]` [P], Totband `|e_t| < 0,03`, ohne D-Anteil, strukturelles Anti-Windup (`INV-PID-1`).
   - **JSD-CUSUM + Catoni-CUSUM (ersetzt defekten Lyapunov-KL):** Symmetrische Jensen-Shannon-Divergenz `J_t = JSD(P_basis ‖ P_t) ∈ [0, ln 2]` (Laplace-Glättung `1e-6`) im einseitigen CUSUM `G_t = max(0, G_{t-1} + (J_t - J_ref - δ_J)) > h_J`, kombiniert mit Catoni-CUSUM in gestufter Eskalation (`Warning` bei einem Wächter → `DriftDetected` + Rückfall auf `Cascade` bei beiden Wächtern oder `G_t > 2 · h_J`).
   - **Cholesky-Discounted-LinUCB (ersetzt Sherman-Morrison):** Direkte `f64`-Cholesky-Faktorisierung (`d ≤ 16`, `< 1 µs` auf ARM64), Feature-Normierung auf `[-1, 1]` und Discounting `A_a ← γ_b A_a + (1 - γ_b) λ I + x x^T` (`γ_b ∈ [0,995; 0,9995]`).
5. **Ergänzte Engineering-Gates (`R-1`, `R-5`, Miri):**
   - `R-1` ergänzt `-F clippy::await_holding_lock -F clippy::await_holding_refcell_ref -F clippy::string_slice` sowie `checked_*`/`saturating_*`-Arithmetik (`clippy::arithmetic_side_effects`) in Parsern, Codecs, Krypto und Budget-Accounting.
   - `R-5` typisiert **alle** Locks im Workspace über ein zentrales `enum LockRank` (inkl. `CommitApplier`, `VisTable`, Indizes, `PendingDelete`, `SubjectKeyRegistry`).
   - Das Miri-Gate gilt für Pointer-, Buffer-, Codec-, FFI-Marshaling- und Miri-fähige SIMD-Tests; für OS-Syscalls (`contextra-sys`), `contextra-ffi` und native SIMD-Kernels treten ASan + UBSan + TSan + `strace`-`fsync`-Nachweis + native `x86_64`/ARM64-Differenztests hinzu.

## Abnahme
Sprungantwort-Test für Velocity-PI (0 positives Feedback, Überschwingen ≤ 20 %); JSD-CUSUM-Stufendrift-Test (erkennt konstanten Drift, 0 `NaN`); Cholesky-LinUCB-Langzeit-Stabilitätstest; P0-Coalescing- & `CTX_ERR_P0_OVERFLOW`-Test; C-ABI-Panic-Abfangtest unter ASan/LSan.
