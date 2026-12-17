# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `storebench_build` - FAIL

error: the lock file <REPO>/Cargo.lock needs to be updated but --locked was passed to prevent this

```
$ cargo build --release --locked -p storebench
# cwd=<REPO> wiederholungen=1 timeout=7200s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T123056Z-aae020e86/tmp

error: the lock file <REPO>/Cargo.lock needs to be updated but --locked was passed to prevent this
If you want to try to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.
```

## `harness_storebench` - SKIPPED

Voraussetzung `storebench_build` ist FAIL (error: the lock file <REPO>/Cargo.lock needs to be updated but --locked was)

```
SKIPPED: Voraussetzung `storebench_build` ist FAIL (error: the lock file <REPO>/Cargo.lock needs to be updated but --locked was)
```

