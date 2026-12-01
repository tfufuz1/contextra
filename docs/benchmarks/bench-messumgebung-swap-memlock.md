# Messumgebung des Benchmark-Runners: Swap- und Memlock-Check

**Stand:** 2026-11-30, gelesen an `tools/contextra_bench_all.py` auf Basis `aa2d3fc` · **Status:** informativ (beschreibt Ist-Verhalten, keine Norm) · **Befunde:** B-01, B-02, B-03 in `bench-20261129T200542Z-befunde-v4.1.md`

Der Setup-Schritt `messumgebung` prüft den Host, bevor gemessen wird.

## Swap (blockierend)

| Punkt | Verhalten |
| --- | --- |
| Quelle | `SwapTotal - SwapFree` aus `/proc/meminfo` (`swap_used_mb`) |
| Grenze | mehr als 1 MiB belegt |
| Folge | Eintrag unter `BLOCKIEREND`; die Schritte der Gruppen `bench` und `harness` werden übersprungen |
| `--tune` | versucht `swapoff -a`, nur wenn `MemAvailable > belegter Swap * 1,3 + 1024 MiB` und root oder sudo ohne Passwort verfügbar ist; am Ende `swapon -a` |
| `--allow-dirty-env` | misst trotzdem; die Ergebnisse gelten als `UNGUELTIG` |
| Profil `smoke` | blockiert nicht |

Nur die **Belegung** zählt. Aktiver, aber leerer Swap blockiert nicht. Geprüft wird beim Setup; je Bench-Schritt wird die Belegung nur als Metrik `swap_mb_vor` festgehalten. Swap, der erst während des Laufs entsteht (B-03: `competitive_kv` belegte beim Build rund 3 GB RSS), löst das Gate nicht erneut aus.

Abhilfe vor einem Lauf:

```bash
grep -E '^Swap(Total|Free)' /proc/meminfo
sudo swapoff -a    # nur bei ausreichend freiem RAM; danach: sudo swapon -a
```

## Memlock (nicht blockierend)

| Bedingung (`RLIMIT_MEMLOCK`) | Einstufung |
| --- | --- |
| Hard-Limit begrenzt und unter 256 MiB | Warnung: `mlock(FailClosed)` in `sys_bench` und im Compliance-Profil scheitert wahrscheinlich |
| sonst, Soft-Limit begrenzt und unter 256 MiB | Info |
| sonst | keine Meldung |

Für Kindprozesse setzt der Runner das Soft-Limit auf das Hard-Limit (`_child_limits`). Das Hard-Limit hebt er nicht an; Fehler dabei werden ignoriert. Die Warnung allein macht keinen Lauf ungültig. Wer `sys_bench` messen will, muss das Limit selbst setzen, im Lauf aus B-02 stand das Hard-Limit bei 8192 KiB.

```bash
ulimit -Sl; ulimit -Hl
# dauerhaft: Eintrag "memlock" in /etc/security/limits.conf, danach neu anmelden
# für systemd-Units: LimitMEMLOCK=infinity
```

## Wo das Ergebnis steht

Im Log des Schritts `messumgebung`, in den Daten `hygiene/messumgebung` (Felder `swap_mb`, `memlock`, `blockierend`, `gate_blockiert`) und in der Umgebungsdatei des Laufs (`swap_in_benutzung_mib`, `memlock(soft,hard)`).

## Nicht Teil dieser Änderung

- Es wurde kein Messlauf ausgeführt; an Swap- und Memlock-Check wurde nichts geändert.
- D-01 bleibt offen: Gilt das Messmedium als unwirksam, setzt der Runner `CONTEXTRA_BENCH_ALLOW_FAST_FS=1`. Das schaltet auch das Rust-Gate `require_real_fsync` ab.
