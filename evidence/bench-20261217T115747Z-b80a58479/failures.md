# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `harness_storebench` - ABGEBROCHEN

Thermik-Notabbruch: CPU 98.6 C >= 98.5 C. storebench JSON nicht lesbar (<REPO>/evidence/bench-20261217T115747Z-b80a58479/harness/storebench.json): [Errno 2] No such file or directory: '<REPO>/evidence/bench-20261217T115747Z-b80a58479/harness/storebench.json' | nach 3 Versuchen zu heiss, Lauf geht weiter

```
$ <REPO>/target/release/storebench all --count 10000 --repeats 1 --settle-secs 0 --write-docs 500 --crash-cycles 50 --out <REPO>/evidence/bench-20261217T115747Z-b80a58479/harness/storebench.json --entscheidung <REPO>/evidence/bench-20261217T115747Z-b80a58479/harness/storebench_ENTSCHEIDUNG.md --stages
# cwd=<REPO> wiederholungen=1 timeout=7200s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T115747Z-b80a58479/tmp

[storebench] Starte Messreihe fuer Backend `contextra` ...
[storebench] Starte Messreihe fuer Backend `sqlite` ...
```

