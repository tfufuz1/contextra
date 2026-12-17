# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `harness_storebench` - UNGUELTIG

storebench n=10000 cold=452.193ms p50=3.23ms load_p99.9=6.706ms bei 25.0 Schreibungen/s SIGKILL: 307 bestaetigt, 0 verloren | 1 Wiederholung(en): nicht entscheidungsfaehig | UNGUELTIG: Absturznachweis nur 307 Bestaetigungen (< 3500)

```
$ <REPO>/target/release/storebench all --count 10000 --repeats 1 --settle-secs 0 --write-docs 500 --crash-cycles 50 --out <REPO>/evidence/bench-20261217T123927Z-be2c546e5/harness/storebench.json --entscheidung <REPO>/evidence/bench-20261217T123927Z-be2c546e5/harness/storebench_ENTSCHEIDUNG.md --stages
# cwd=<REPO> wiederholungen=1 timeout=7200s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T123927Z-be2c546e5/tmp

[storebench] Starte Messreihe fuer Backend `contextra` ...
[storebench] Starte Messreihe fuer Backend `sqlite` ...
[storebench] Fertig: <REPO>/evidence/bench-20261217T123927Z-be2c546e5/harness/storebench.json | Empfehlung: Wechsel
```

