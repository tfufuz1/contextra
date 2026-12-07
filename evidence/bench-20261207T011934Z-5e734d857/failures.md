# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `messumgebung` - FAIL

Messumgebung ungueltig, bench/harness werden uebersprungen: Swap in Benutzung (7082 MiB, I/O=46 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`) | Abhilfe: --tune (root/sudo), Host beruhigen, oder --allow-dirty-env (Ergebnisse UNGUELTIG)

```
BLOCKIEREND:
Swap in Benutzung (7082 MiB, I/O=46 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`)
WARNUNGEN:
RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)
INFO:
FSYNC: {"overwrite": {"min_us": 2910.238, "median_us": 4512.674, "p99_us": 16882.132}, "append": {"min_us": 2912.803, "median_us": 4588.355, "p99_us": 148346.827}, "fstype": "ext4", "source": "/dev/nvme0n1p3[/freddy/Projekte/contextra]", "options": "rw,noatime", "eatmydata": false}
```

## `bench__bench__competitive_kv` - SKIPPED

Messumgebung ungueltig (siehe Schritt `messumgebung`); --tune, Host beruhigen oder --allow-dirty-env

```
SKIPPED: Messumgebung ungueltig (siehe Schritt `messumgebung`); --tune, Host beruhigen oder --allow-dirty-env
```

