# D-190 — C-ABI als dritte Unsafe-Insel

**Status:** Angenommen, Umsetzung `B-48` · **Ergänzt:** R-2 · **SPEC:** §4 R-2, §8.5

## Kontext
Es gibt kein `extern "C"` im Workspace (**Statisch geprüft**). C- und C++-Robotikstacks können Contextra nicht einbinden. Zeiger aus C zu lesen erfordert `unsafe`, R-2 erlaubt das nur in zwei Crates.

## Optionen
- **A: Zeigerzugriffe in `contextra-sys`.** Verworfen: Ring 0 bekäme Wissen über die Fassade.
- **B: Generator wie `cxx`.** Verworfen: bindet an C++, kein stabiles C.
- **C: Neues Crate `contextra-ffi` in Ring 4 als dritte Insel.** Gewählt.

## Entscheidung
1. `contextra-ffi` hängt nur von `contextra` (und `contextra-types` für Status-/Fehlerzuordnung) ab. `unsafe` ist nur an der Grenze erlaubt: Zeiger prüfen, in sichere Typen kopieren, Ergebnis übergeben. Keine Fachlogik im Crate.
2. Undurchsichtige Handles (`CtxHandle`), feste `int32_t`-Statuscodes (1:1-Abbildung von `ErrorClass`, nur am Ende erweiterbar). Eingabestrukturen wie `CtxOpenOptions` (`struct_size`, `data_dir`, `profile`, `key_kind`, `key_bytes`, `timeout_ms`) beginnen mit `struct_size`; Schlüsselbytes werden sofort kopiert und beim Verlassen genullt.
3. Speicher gibt frei, wer ihn angelegt hat: `ctx_result_free` für Ergebnisse. Eingaben werden kopiert, kein Zeiger wird über den Aufruf hinaus gehalten. Texte sind Zeiger plus Länge in UTF-8.
4. Kein Panic verlässt die Grenze: `catch_unwind` je Funktion, danach ist das Handle gesperrt und liefert `CTX_ERR_INTERNAL`. Das wirkt nur mit `panic = "unwind"`. Ausgeliefert wird daher das Profil `release`, **nicht** `release-dist` oder `release-abort`.
5. `ctx_last_error` ist thread-lokal, wird bei jedem erfolgreichen FFI-Aufruf im selben Thread geleert und enthält niemals Geheimnisse.
6. Das Handle besitzt seine eigene Laufzeit und einen `AtomicUsize`-Zähler aktiver Aufrufe. Aufrufe sind aus mehreren Threads erlaubt; `ctx_close` prüft den Zähler und liefert `CTX_ERR_BUSY` ohne Freigabe, falls noch ein Aufruf läuft (zusätzlich zur C-Vertragspflicht, alle Threads vor `ctx_close` zu beenden).
7. Jeder wartende Aufruf hat eine Frist in Millisekunden, `0` heißt „nicht warten“. Unbegrenztes Warten gibt es nicht.
8. `ctx_abi_version()` plus eingecheckter Header, den ein Gate gegen den erzeugten vergleicht.

Umfang (Release 1.1, `D-195`): `ctx_open`, `ctx_create_collection`, `ctx_try_observe`, `ctx_flush`, `ctx_search` (L1-Struktursuche ohne Packer-Overhead), `ctx_recall`, `ctx_result_free`, `ctx_erase_source`, `ctx_health`, `ctx_prepare_shutdown`, `ctx_close`, `ctx_abi_version`, `ctx_last_error`.

## Konsequenzen
`capabilities.toml`, `UNSAFE_ISLANDS` in `tests/arch/src/lib.rs` und R-2 ändern sich **im selben Commit** wie die Anlage des Crates. Bis dahin bleiben es zwei Inseln.

## Abnahme
C-Programm aus CI gebaut und unter ASan/LSan grün, Nullzeiger und ungültiges UTF-8 liefern Fehlercodes, erzwungener Panic endet nicht im Prozessabbruch, ABI-Gate einmal absichtlich rot.
